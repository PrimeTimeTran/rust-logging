use std::io;

use tracing::Dispatch;
use tracing_subscriber::{EnvFilter, fmt::MakeWriter, prelude::*};

use crate::format::FormatConfig;
use crate::function::supports_stderr_color;
use crate::preset::FormatPreset;
use crate::recorder::Recorder;
use crate::source_formatter::SourceFormatter;

/// How many spans, and how many events, the recorder keeps.
const RECORD_LIMIT: usize = 10_000;

// ============================================================
//  TRACING SUBSCRIBER CONFIGURATION
// ============================================================

/// Sends logs to stderr and records every span and event in memory.
///
/// `RUST_LOG` controls what is printed.
/// The recorder independently captures spans and events.
pub fn init_tracing() -> Recorder {
	init_tracing_with(FormatConfig::from(FormatPreset::Development))
}

/// Initializes tracing with a custom formatting configuration.
pub fn init_tracing_with(mut config: FormatConfig) -> Recorder {
	let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("trace"));
	config.colors &= supports_stderr_color();

	let (subscriber, recorder) = connect(config, filter, io::stderr);
	subscriber.init();
	recorder
}

/// Joins the printer and the recorder. `filter` only applies to the printer.
fn connect<W>(config: FormatConfig, filter: EnvFilter, writer: W) -> (impl Into<Dispatch>, Recorder)
where
	W: for<'w> MakeWriter<'w> + Send + Sync + 'static,
{
	let printer = tracing_subscriber::fmt::layer()
		.with_ansi(config.colors)
		.event_format(SourceFormatter::new(config))
		.with_writer(writer)
		.with_filter(filter);
	let recorder = Recorder::new(RECORD_LIMIT);

	let subscriber = tracing_subscriber::registry()
		.with(printer)
		.with(recorder.clone());
	(subscriber, recorder)
}

#[cfg(test)]
mod tests {
	use std::sync::atomic::{AtomicUsize, Ordering};

	use super::*;

	/// Counts how often the printer asks for somewhere to write.
	static PRINTED: AtomicUsize = AtomicUsize::new(0);

	fn writer() -> io::Sink {
		PRINTED.fetch_add(1, Ordering::Relaxed);
		io::sink()
	}

	#[test]
	fn the_filter_hides_logs_but_they_are_still_recorded() {
		let config = FormatConfig::from(FormatPreset::Minimal);
		let (subscriber, recorder) = connect(config, EnvFilter::new("warn"), writer);
		tracing::dispatcher::with_default(&subscriber.into(), || {
			let _span = tracing::info_span!("work").entered();
			tracing::trace!("hidden");
			tracing::error!("printed");
		});

		assert_eq!(PRINTED.load(Ordering::Relaxed), 1);
		let recording = recorder.read();
		let span = recording.children(None).next().unwrap();
		let messages: Vec<_> = recording
			.events(Some(span.id))
			.map(|event| event.message.as_str())
			.collect();
		assert_eq!(messages, ["hidden", "printed"]);
	}
}
