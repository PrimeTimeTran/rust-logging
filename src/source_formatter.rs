use crate::colors::*;
use crate::r#function::{supports_stderr_color, *};

use std::fmt;

use tracing::Event;
use tracing_subscriber::{
	fmt::{
		FmtContext,
		format::{FormatEvent, FormatFields, Writer},
	},
	registry::LookupSpan,
};

pub struct SourceFormatter;

impl<S, N> FormatEvent<S, N> for SourceFormatter
where
	S: tracing::Subscriber + for<'a> LookupSpan<'a>,
	N: for<'writer> FormatFields<'writer> + 'static,
{
	fn format_event(
		&self,
		ctx: &FmtContext<'_, S, N>,
		mut writer: Writer<'_>,
		event: &Event<'_>,
	) -> fmt::Result {
		let metadata = event.metadata();
		let color = supports_stderr_color();

		let reset = if color { RESET } else { "" };
		let dim = if color { DIM } else { "" };
		let bold = if color { BOLD } else { "" };

		let level_color = if color {
			match *metadata.level() {
				tracing::Level::TRACE => TRACE,
				tracing::Level::DEBUG => DEBUG,
				tracing::Level::INFO => INFO,
				tracing::Level::WARN => WARNING,
				tracing::Level::ERROR => ERROR,
			}
		} else {
			""
		};

		let timestamp = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%.6f");

		write!(
			writer,
			"{dim}{}{reset} {}{:>5}{reset} {dim}{}:{reset} ",
			timestamp,
			level_color,
			metadata.level(),
			metadata.target(),
		)?;

		if let (Some(file), Some(line)) = (metadata.file(), metadata.line()) {
			if let Some(path) = resolve_source_path(file) {
				write!(writer, "{bold}{}:{}{reset}: ", path.display(), line)?;
			} else {
				write!(writer, "{bold}{}:{}{reset}: ", file, line)?;
			}
		}

		ctx.format_fields(writer.by_ref(), event)?;

		writeln!(writer)
	}
}
