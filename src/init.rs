use std::io;

use tracing_subscriber::{EnvFilter, prelude::*};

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
pub fn init_tracing_with(config: FormatConfig) -> Recorder {
	let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("trace"));

	let printer = tracing_subscriber::fmt::layer()
		.event_format(SourceFormatter::new(config.clone()))
		.with_ansi(config.colors && supports_stderr_color())
		.with_writer(io::stderr)
		.with_filter(filter);

	let recorder = Recorder::new(RECORD_LIMIT);

	tracing_subscriber::registry()
		.with(printer)
		.with(recorder.clone())
		.init();

	recorder
}
