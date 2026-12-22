use std::io;

use tracing_subscriber::{EnvFilter, prelude::*};

use crate::function::supports_stderr_color;
use crate::recorder::Recorder;
use crate::source_formatter::SourceFormatter;

/// How many spans, and how many events, the recorder keeps.
const RECORD_LIMIT: usize = 10_000;

// ============================================================
//  4. TRACING SUBSCRIBER CONFIGURATION
// ============================================================

/// Sends logs to stderr and records every span and event in memory.
///
/// `RUST_LOG` only filters what is printed; the recorder always gets everything.
/// Ignore the returned recorder if you don't need to read it back.
pub fn init_tracing() -> Recorder {
	let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("trace"));
	let printer = tracing_subscriber::fmt::layer()
		.event_format(SourceFormatter)
		.with_ansi(supports_stderr_color())
		.with_writer(io::stderr)
		.with_filter(filter);
	let recorder = Recorder::new(RECORD_LIMIT);

	tracing_subscriber::registry()
		.with(printer)
		.with(recorder.clone())
		.init();
	recorder
}
