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
	fn http_status_color(&self, code: u16) -> &'static str {
		if !self.color {
			return "";
		}

		match code {
			100..=199 => CYAN,
			200..=299 => SUCCESS,
			300..=399 => BLUE,
			400..=499 => WARNING,
			500..=599 => ERROR,
			_ => "",
		}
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

		let rendered = format!("{value:?}");

		let semantic_color = if field.name() == "status_code" {
			rendered
				.parse::<u16>()
				.ok()
				.map(|code| self.http_status_color(code))
				.unwrap_or("")
		} else {
			""
		};

		let reset = if self.color { RESET } else { "" };

		let _ = write!(
			self.writer,
			"{}={}{}{}{}",
			field.name(),
			semantic_color,
			rendered,
			reset,
			"",
		);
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
		use std::fmt::Write as FmtWrite;

		let metadata = event.metadata();
		let color = self.config.colors && supports_stderr_color();

		let reset = if color { RESET } else { "" };
		let dim = if color { DIM } else { "" };
		let bold = if color { BOLD } else { "" };

		let mut prefix = Vec::<String>::new();

		// ====================================================
		// 1. TIMESTAMP
		// ====================================================

		let now = chrono::Local::now();

		let timestamp = match self.config.timestamp {
			TimestampFormat::None => None,
			TimestampFormat::Time => Some(now.format("%H:%M:%S").to_string()),
			TimestampFormat::DateTime => Some(now.format("%Y-%m-%d %H:%M:%S").to_string()),
			TimestampFormat::Iso8601 => Some(now.format("%Y-%m-%dT%H:%M:%S%.6f").to_string()),
			TimestampFormat::UnixMillis => Some(now.timestamp_millis().to_string()),
		};

		if let Some(timestamp) = timestamp {
			prefix.push(format!("{dim}{timestamp}{reset}"));
		}

		// ====================================================
		// 2. LEVEL
		// ====================================================

		let level = match self.config.level {
			LevelFormat::None => None,
			LevelFormat::Compact => Some(
				match *metadata.level() {
					tracing::Level::TRACE => "T",
					tracing::Level::DEBUG => "D",
					tracing::Level::INFO => "I",
					tracing::Level::WARN => "W",
					tracing::Level::ERROR => "E",
				}
				.to_string(),
			),
			LevelFormat::Icon => Some(match *metadata.level() {
				tracing::Level::TRACE => format!("{MAGENTA}👑 TRACE{RESET}"),
				tracing::Level::DEBUG => format!("{CYAN}🐛 DEBUG{RESET}"),
				tracing::Level::INFO => format!("{BLUE}ℹ️  INFO {RESET}"),
				tracing::Level::WARN => format!("{YELLOW}⚠️  WARN {RESET}"),
				tracing::Level::ERROR => format!("{RED}❌ ERROR{RESET}"),
			}),
			LevelFormat::Padded => Some(format!("{:>5}", metadata.level())),
			LevelFormat::Standard => Some(metadata.level().to_string()),
		};

		if let Some(level) = level {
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

			prefix.push(format!("{level_color}{level}{reset}"));
		}

		// ====================================================
		// 3. TARGET
		// ====================================================

		let target = match self.config.target {
			TargetFormat::None => None,

			TargetFormat::Short => metadata.target().split("::").next().map(str::to_string),

			TargetFormat::Full => Some(metadata.target().to_string()),
		};

		if let Some(target) = target {
			prefix.push(format!("{dim}{target}:{reset}"));
		}

		// ====================================================
		// 4. SOURCE LOCATION
		// ====================================================

		if let Some(file) = metadata.file() {
			let line = metadata.line();

			let source = match self.config.source {
				SourceFormat::None => None,

				SourceFormat::File => std::path::Path::new(file)
					.file_name()
					.map(|name| name.to_string_lossy().into_owned()),

				SourceFormat::FileLine => std::path::Path::new(file)
					.file_name()
					.map(|name| match line {
						Some(line) => format!("{}:{line}", name.to_string_lossy()),
						None => name.to_string_lossy().into_owned(),
					}),

				SourceFormat::Relative => {
					let path = resolve_source_path(file).unwrap_or_else(|| std::path::PathBuf::from(file));

					let relative = std::env::current_dir()
						.ok()
						.and_then(|cwd| path.strip_prefix(cwd).ok())
						.map(|path| path.to_path_buf())
						.unwrap_or(path);

					Some(match line {
						Some(line) => format!("{}:{line}", relative.display()),
						None => relative.display().to_string(),
					})
				}

				SourceFormat::Absolute => {
					let path = resolve_source_path(file).unwrap_or_else(|| std::path::PathBuf::from(file));

					Some(match line {
						Some(line) => format!("{}:{line}", path.display()),
						None => path.display().to_string(),
					})
				}
			};

			if let Some(source) = source {
				prefix.push(format!("{bold}{source}{reset}:"));
			}
		}

		// ====================================================
		// 5. EVENT FIELDS
		// ====================================================

		if !prefix.is_empty() {
			write!(writer, "{} ", prefix.join(" "))?;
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
