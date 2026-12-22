use std::io::{self, Write};

use crate::recorder::{Fields, Recorder, Recording, SpanId, SpanRecord};

/// A position in the recorded span tree. Moving never prints and printing never
/// moves, so arrow keys or a TUI can reuse the same moves.
pub struct Browser {
	recorder: Recorder,
	/// `None` is the top level, outside every span.
	current: Option<SpanId>,
}

impl Browser {
	pub fn new(recorder: Recorder) -> Self {
		Self {
			recorder,
			current: None,
		}
	}

	// ----- Moving -----

	/// Enters the `n`th child span, counting from 1. False if there isn't one.
	pub fn down(&mut self, n: usize) -> bool {
		let child = self.child(&self.recorder.read(), n);
		if child.is_some() {
			self.current = child;
		}
		child.is_some()
	}

	fn child(&self, recording: &Recording, n: usize) -> Option<SpanId> {
		let span = recording.children(self.current).nth(n.checked_sub(1)?)?;
		Some(span.id)
	}

	/// Goes to the containing span. False if already at the top.
	pub fn up(&mut self) -> bool {
		let Some(current) = self.current else {
			return false;
		};
		self.current = self.recorder.read().parent(current);
		true
	}

	// ----- Printing -----

	/// Where we are, e.g. `/demo_spans/demo_span`.
	pub fn path(&self) -> String {
		let recording = self.recorder.read();
		let mut names = Vec::new();
		let mut next = self.current;
		while let Some(id) = next {
			names.push(recording.span(id).map_or("(dropped)", |span| span.name));
			next = recording.parent(id);
		}
		names.reverse();
		format!("/{}", names.join("/"))
	}

	/// One line per child span, numbered for [`down`](Self::down).
	pub fn spans(&self) -> Vec<String> {
		let recording = self.recorder.read();
		recording
			.children(self.current)
			.enumerate()
			.map(|(index, span)| {
				format!(
					"  {:>3}  {}{}  [{}, {} spans, {} events]",
					index + 1,
					span.name,
					fields(&span.fields),
					duration(span),
					recording.children(Some(span.id)).count(),
					recording.events(Some(span.id)).count(),
				)
			})
			.collect()
	}

	/// One line per event logged directly in the `n`th child span, or in the
	/// current span for `None`.
	pub fn events(&self, n: Option<usize>) -> Vec<String> {
		let recording = self.recorder.read();
		let span = match n {
			None => self.current,
			Some(n) => match self.child(&recording, n) {
				Some(id) => Some(id),
				None => return Vec::new(),
			},
		};
		recording
			.events(span)
			.map(|event| {
				format!(
					"  +{:.3}s {:>5} {}{}",
					event.at.duration_since(recording.started).as_secs_f64(),
					event.level,
					event.message,
					fields(&event.fields),
				)
			})
			.collect()
	}

	/// Prints the child spans.
	pub fn list(&self, out: &mut dyn Write) -> io::Result<()> {
		let spans = self.spans();
		if spans.is_empty() {
			writeln!(out, "  no spans here")?;
		}
		spans.iter().try_for_each(|line| writeln!(out, "{line}"))
	}

	/// Prints the current span and the events logged directly in it.
	pub fn show(&self, out: &mut dyn Write) -> io::Result<()> {
		write!(out, "{}", self.path())?;
		if let Some(span) = self
			.current
			.and_then(|id| self.recorder.read().span(id).cloned())
		{
			let took = duration(&span);
			write!(out, "{}  [{took}, {}]", fields(&span.fields), span.target)?;
		}
		writeln!(out)?;
		let events = self.events(None);
		events.iter().try_for_each(|line| writeln!(out, "{line}"))
	}

	/// Prints the totals since the program started.
	pub fn stats(&self, out: &mut dyn Write) -> io::Result<()> {
		let recording = self.recorder.read();
		writeln!(out, "  running {:.1?}", recording.started.elapsed())?;
		writeln!(out, "  spans   {}", recording.total_spans)?;
		writeln!(out, "  events  {}", recording.total_events)?;
		for (level, count) in &recording.levels {
			writeln!(out, "  {level:>7} {count}")?;
		}
		Ok(())
	}
}

fn duration(span: &SpanRecord) -> String {
	match span.duration() {
		Some(duration) => format!("{duration:.1?}"),
		None => "running".into(),
	}
}

fn fields(fields: &Fields) -> String {
	fields
		.iter()
		.map(|(name, value)| format!(" {name}={value}"))
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;
	use tracing_subscriber::prelude::*;

	#[test]
	fn moves_through_the_tree() {
		let recorder = Recorder::new(100);
		let subscriber = tracing_subscriber::registry().with(recorder.clone());
		tracing::subscriber::with_default(subscriber, || {
			tracing::info_span!("first").in_scope(|| {});
			let _second = tracing::info_span!("second").entered();
			tracing::info_span!("child").in_scope(|| tracing::info!("hello"));
		});

		let mut browser = Browser::new(recorder);
		assert!(!browser.up());
		assert!(!browser.down(0) && !browser.down(3));
		assert!(browser.down(2) && browser.down(1));
		assert_eq!(browser.path(), "/second/child");

		assert!(browser.spans().is_empty());
		assert!(browser.events(None)[0].contains("INFO hello"));
		assert!(browser.events(Some(1)).is_empty());

		let mut out = Vec::new();
		browser.show(&mut out).unwrap();
		assert!(String::from_utf8(out).unwrap().contains("INFO hello"));

		assert!(browser.up() && browser.up());
		assert_eq!(browser.path(), "/");
	}
}
