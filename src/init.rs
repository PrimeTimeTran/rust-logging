use std::{
	io::{self, IsTerminal},
	path::{Path, PathBuf},
};

use crate::source_formatter::SourceFormatter;

// ============================================================
//  4. TRACING SUBSCRIBER CONFIGURATION
// ============================================================

pub fn init_tracing() {
	use tracing_subscriber::EnvFilter;
	let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("trace"));
	tracing_subscriber::fmt()
		.event_format(SourceFormatter)
		.fmt_fields(tracing_subscriber::fmt::format::DefaultFields::new())
		.with_env_filter(filter)
		.with_writer(io::stderr)
		.init();
}
