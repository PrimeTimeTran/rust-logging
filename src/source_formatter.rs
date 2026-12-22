use std::fmt;

use tracing::Event;
use tracing_subscriber::{
	fmt::{
		FmtContext,
		format::{FormatEvent, FormatFields, Writer},
	},
	registry::LookupSpan,
};

use crate::colors::*;
use crate::format::{FormatConfig, LevelFormat, SourceFormat, TargetFormat, TimestampFormat};
use crate::r#function::{supports_stderr_color, *};

struct EventFieldFormatter<'a, 'writer> {
	writer: &'a mut Writer<'writer>,
	color: bool,
	first: bool,
}

impl EventFieldFormatter<'_, '_> {
	fn separator(&mut self) -> fmt::Result {
		if !self.first {
			write!(self.writer, " ")?;
		}

		self.first = false;
		Ok(())
	}
}

impl tracing::field::Visit for EventFieldFormatter<'_, '_> {
	fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
		let _ = self.separator();

		if field.name() == "message" {
			let _ = write!(self.writer, "{value}");
			return;
		}

		let semantic_color = if self.color {
			match (field.name(), value) {
				("status", "trace") => TRACE,
				("status", "debug") => DEBUG,
				("status", "info") => INFO,
				("status", "warn" | "warning") => WARNING,
				("status", "error") => ERROR,
				("status", "success") => SUCCESS,
				("status", "mark") => ORANGE,
				("status", "focus") => FOCUS,
				("status", "guard") => BROWN,
				("status", "support") => SUPPORT,

				("role", "focus") => FOCUS,
				("role", "guard") => BROWN,
				("role", "support") => SUPPORT,

				_ => "",
			}
		} else {
			""
		};

		let reset = if self.color { RESET } else { "" };

		let _ = write!(
			self.writer,
			"{}={}{}{}",
			field.name(),
			semantic_color,
			value,
			reset,
		);
	}
	fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn fmt::Debug) {
		let _ = self.separator();

		if field.name() == "message" {
			let _ = write!(self.writer, "{value:?}");
			return;
		}

		let reset = if self.color { RESET } else { "" };

		let _ = write!(self.writer, "{}={:?}{}", field.name(), value, reset,);
	}
}

pub struct SourceFormatter {
	config: FormatConfig,
}

impl SourceFormatter {
	pub fn new(config: FormatConfig) -> Self {
		Self { config }
	}
}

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
		let color = self.config.colors && supports_stderr_color();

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

		let mut fields = EventFieldFormatter {
			writer: &mut writer,
			color,
			first: true,
		};

		event.record(&mut fields);

		writeln!(writer)
	}
}
