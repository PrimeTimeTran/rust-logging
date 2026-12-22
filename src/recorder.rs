use std::{
	collections::{BTreeMap, VecDeque},
	fmt,
	sync::{Arc, Mutex, MutexGuard, PoisonError},
	time::{Duration, Instant},
};

use tracing::{
	Event, Level, Subscriber,
	field::{Field, Visit},
	span::{Attributes, Id, Record},
};
use tracing_subscriber::{
	layer::{Context, Layer},
	registry::LookupSpan,
};

/// Our own span id. `tracing` reuses its ids once a span closes; these are
/// never reused, and count up in the order spans were opened.
pub type SpanId = u64;

pub type Fields = Vec<(&'static str, String)>;

#[derive(Clone, Debug)]
pub struct SpanRecord {
	pub id: SpanId,
	pub parent: Option<SpanId>,
	pub name: &'static str,
	pub target: &'static str,
	pub level: Level,
	pub fields: Fields,
	pub started: Instant,
	/// `None` while the span is still open.
	pub ended: Option<Instant>,
}

impl SpanRecord {
	pub fn duration(&self) -> Option<Duration> {
		Some(self.ended?.duration_since(self.started))
	}
}

#[derive(Debug)]
pub struct EventRecord {
	/// `None` when it was logged outside any span.
	pub span: Option<SpanId>,
	pub at: Instant,
	pub level: Level,
	pub target: &'static str,
	pub message: String,
	pub fields: Fields,
}

/// Everything seen since the start of the program. Only the newest spans and
/// events are kept, but the totals count all of them.
#[derive(Debug)]
pub struct Recording {
	pub started: Instant,
	pub total_spans: u64,
	pub total_events: u64,
	/// Total events per level, `ERROR` first.
	pub levels: BTreeMap<Level, u64>,
	spans: BTreeMap<SpanId, SpanRecord>,
	events: VecDeque<EventRecord>,
	limit: usize,
}

impl Recording {
	fn new(limit: usize) -> Self {
		Self {
			started: Instant::now(),
			total_spans: 0,
			total_events: 0,
			levels: BTreeMap::new(),
			spans: BTreeMap::new(),
			events: VecDeque::new(),
			limit,
		}
	}

	pub fn span(&self, id: SpanId) -> Option<&SpanRecord> {
		self.spans.get(&id)
	}

	/// The span containing `id`, if it is still kept.
	pub fn parent(&self, id: SpanId) -> Option<SpanId> {
		self
			.span(id)?
			.parent
			.filter(|id| self.spans.contains_key(id))
	}

	/// Spans directly inside `parent`, oldest first. `None` gives the top level.
	pub fn children(&self, parent: Option<SpanId>) -> impl Iterator<Item = &SpanRecord> {
		self
			.spans
			.values()
			.filter(move |span| self.parent(span.id) == parent)
	}

	/// Events logged directly in `span`, oldest first. `None` gives those
	/// logged outside any span.
	pub fn events(&self, span: Option<SpanId>) -> impl Iterator<Item = &EventRecord> {
		self.events.iter().filter(move |event| event.span == span)
	}

	fn add_span(&mut self, mut span: SpanRecord) -> SpanId {
		self.total_spans += 1;
		span.id = self.total_spans;
		let id = span.id;
		self.spans.insert(id, span);
		if self.spans.len() > self.limit {
			// Open spans stay, since they are still being filled in.
			let oldest = self.spans.values().find(|span| span.ended.is_some());
			if let Some(oldest) = oldest.map(|span| span.id) {
				self.spans.remove(&oldest);
			}
		}
		id
	}

	fn add_event(&mut self, event: EventRecord) {
		self.total_events += 1;
		*self.levels.entry(event.level).or_default() += 1;
		self.events.push_back(event);
		if self.events.len() > self.limit {
			self.events.pop_front();
		}
	}
}

/// A `tracing` layer that saves every span and event. Clones share the same
/// recording: give one to the subscriber and keep one to read from.
#[derive(Clone, Debug)]
pub struct Recorder(Arc<Mutex<Recording>>);

impl Recorder {
	/// Keeps up to `limit` spans and `limit` events.
	pub fn new(limit: usize) -> Self {
		Self(Arc::new(Mutex::new(Recording::new(limit))))
	}

	/// Locks the recording. Logging while holding this deadlocks.
	pub fn read(&self) -> MutexGuard<'_, Recording> {
		self.0.lock().unwrap_or_else(PoisonError::into_inner)
	}
}

// In the hooks below, field values are formatted before locking, because a
// value's `Debug` impl is free to log.
impl<S> Layer<S> for Recorder
where
	S: Subscriber + for<'a> LookupSpan<'a>,
{
	fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
		let Some(span) = ctx.span(id) else { return };
		let mut values = Values::default();
		attrs.record(&mut values);
		let record = SpanRecord {
			id: 0, // assigned by `add_span`
			parent: span
				.parent()
				.and_then(|parent| parent.extensions().get::<RecordedAs>().map(|id| id.0)),
			name: attrs.metadata().name(),
			target: attrs.metadata().target(),
			level: *attrs.metadata().level(),
			fields: values.fields,
			started: Instant::now(),
			ended: None,
		};
		let id = self.read().add_span(record);
		span.extensions_mut().insert(RecordedAs(id));
	}

	fn on_record(&self, id: &Id, values: &Record<'_>, ctx: Context<'_, S>) {
		let mut new = Values::default();
		values.record(&mut new);
		self.update(id, &ctx, |span| {
			for (name, value) in new.fields {
				match span.fields.iter_mut().find(|field| field.0 == name) {
					Some(field) => field.1 = value,
					None => span.fields.push((name, value)),
				}
			}
		});
	}

	fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
		let mut values = Values::default();
		event.record(&mut values);
		let span = ctx
			.event_span(event)
			.and_then(|span| span.extensions().get::<RecordedAs>().map(|id| id.0));
		self.read().add_event(EventRecord {
			span,
			at: Instant::now(),
			level: *event.metadata().level(),
			target: event.metadata().target(),
			message: values.message,
			fields: values.fields,
		});
	}

	fn on_close(&self, id: Id, ctx: Context<'_, S>) {
		self.update(&id, &ctx, |span| span.ended = Some(Instant::now()));
	}
}

impl Recorder {
	fn update<S>(&self, id: &Id, ctx: &Context<'_, S>, change: impl FnOnce(&mut SpanRecord))
	where
		S: Subscriber + for<'a> LookupSpan<'a>,
	{
		let recorded = ctx
			.span(id)
			.and_then(|span| span.extensions().get::<RecordedAs>().map(|id| id.0));
		if let Some(id) = recorded {
			if let Some(span) = self.read().spans.get_mut(&id) {
				change(span);
			}
		}
	}
}

/// Stored on the live `tracing` span to link it to our record.
struct RecordedAs(SpanId);

#[derive(Default)]
struct Values {
	message: String,
	fields: Fields,
}

impl Visit for Values {
	fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
		let value = format!("{value:?}");
		if field.name() == "message" {
			self.message = value;
		} else {
			self.fields.push((field.name(), value));
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use tracing_subscriber::prelude::*;

	fn record(limit: usize, run: impl FnOnce()) -> Recorder {
		let recorder = Recorder::new(limit);
		let subscriber = tracing_subscriber::registry().with(recorder.clone());
		tracing::subscriber::with_default(subscriber, run);
		recorder
	}

	#[test]
	fn records_nesting_fields_and_totals() {
		let recorder = record(100, || {
			tracing::warn!("outside");
			let _outer = tracing::info_span!("outer", id = 7).entered();
			let inner = tracing::info_span!("inner", result = tracing::field::Empty).entered();
			tracing::info!(ok = true, "inside");
			inner.record("result", "done");
		});
		let recording = recorder.read();

		let outer = recording.children(None).next().unwrap();
		assert_eq!(
			(outer.name, &outer.fields),
			("outer", &vec![("id", "7".into())])
		);
		let inner = recording.children(Some(outer.id)).next().unwrap();
		assert_eq!(inner.fields, [("result", "\"done\"".to_owned())]);
		assert!(inner.duration().is_some());

		let event = recording.events(Some(inner.id)).next().unwrap();
		assert_eq!(event.message, "inside");
		assert_eq!(event.fields, [("ok", "true".to_owned())]);
		assert_eq!(recording.events(None).next().unwrap().message, "outside");

		assert_eq!((recording.total_spans, recording.total_events), (2, 2));
		assert_eq!(recording.levels[&Level::WARN], 1);
	}

	#[test]
	fn open_spans_have_no_duration() {
		let mut span = None;
		let recorder = record(100, || span = Some(tracing::info_span!("open")));
		assert!(
			recorder
				.read()
				.children(None)
				.next()
				.unwrap()
				.duration()
				.is_none()
		);
	}

	#[test]
	fn drops_the_oldest_but_keeps_counting() {
		let recorder = record(2, || {
			let _open = tracing::info_span!("open").entered();
			for n in 0..5 {
				tracing::info_span!("work", n).in_scope(|| tracing::info!(n, "step"));
			}
		});
		let recording = recorder.read();
		assert_eq!((recording.total_spans, recording.total_events), (6, 5));
		assert_eq!((recording.spans.len(), recording.events.len()), (2, 2));
		// The open span survived, with the newest one inside it.
		let open = recording.children(None).next().unwrap();
		assert_eq!(open.name, "open");
		assert_eq!(
			recording.children(Some(open.id)).next().unwrap().fields[0].1,
			"4"
		);
	}
}
