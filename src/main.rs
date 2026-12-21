#![warn(unused)]

use std::io::{self, IsTerminal, Read};
use std::path::{Path, PathBuf};

// ============================================================
//  0. TERMINAL PRESENTATION
// ============================================================

pub mod colors {
	pub const RESET: &str = "\x1b[0m";

	pub const DIM: &str = "\x1b[2m";
	pub const BOLD: &str = "\x1b[1m";

	pub const CYAN: &str = "\x1b[36m";
	pub const GREEN: &str = "\x1b[32m";
	pub const YELLOW: &str = "\x1b[33m";
	pub const RED: &str = "\x1b[31m";
	pub const MAGENTA: &str = "\x1b[35m";
}

fn supports_color() -> bool {
	io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none()
}

fn supports_stderr_color() -> bool {
	io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none()
}

fn resolve_source_path(file: &str) -> Option<PathBuf> {
	let path = Path::new(file);

	if path.is_absolute() {
		return path.canonicalize().ok();
	}

	// Search from the crate directory upward.
	let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));

	manifest_dir
		.ancestors()
		.map(|ancestor| ancestor.join(path))
		.find(|candidate| candidate.is_file())
		.and_then(|candidate| candidate.canonicalize().ok())
}

// ============================================================
//  1. SECTION HEADER SYSTEM
// ============================================================

struct SectionHeader {
	title: String,
	left: String,
	right: String,
	lines: Vec<String>,
}

impl SectionHeader {
	fn new(title: impl Into<String>) -> Self {
		Self {
			title: title.into(),
			left: String::new(),
			right: String::new(),
			lines: Vec::new(),
		}
	}

	// Top-row corner labels.
	fn corners(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
		self.left = left.into();
		self.right = right.into();
		self
	}

	// Additional header rows.
	fn line(mut self, text: impl Into<String>) -> Self {
		self.lines.push(text.into());
		self
	}

	fn print(self) {
		let width = terminal_size::terminal_size()
			.map(|(terminal_size::Width(w), _)| w as usize)
			.unwrap_or(80);

		// Reserve space for borders and padding.
		let inner = width.saturating_sub(4).max(16);

		let color = supports_color();

		let cyan = if color { colors::CYAN } else { "" };
		let bold = if color { colors::BOLD } else { "" };
		let dim = if color { colors::DIM } else { "" };
		let reset = if color { colors::RESET } else { "" };

		let border = format!("+{}+", "-".repeat(inner + 2));

		println!();
		println!("{cyan}{border}{reset}");

		// Corner labels.
		let left = &self.left;
		let right = &self.right;

		let available = inner.saturating_sub(left.len() + right.len());

		let padding = " ".repeat(available);

		println!("{cyan}|{reset} {bold}{left}{reset}{padding}{dim}{right}{reset} {cyan}|{reset}");

		// Title.
		let title = &self.title;
		let title_padding = inner.saturating_sub(title.len());

		println!(
			"{cyan}|{reset} {bold}{title}{reset}{} {cyan}|{reset}",
			" ".repeat(title_padding)
		);

		// Additional header rows.
		if !self.lines.is_empty() {
			println!("{cyan}|{reset}{} {cyan}|{reset}", " ".repeat(inner + 1));
		}

		for line in &self.lines {
			let padding = inner.saturating_sub(line.len());

			println!(
				"{cyan}|{reset} {line}{} {cyan}|{reset}",
				" ".repeat(padding)
			);
		}

		println!("{cyan}{border}{reset}");
		println!();
	}
}

// ============================================================
//  2. STANDARD I/O
// ============================================================

fn demo_io() {
	SectionHeader::new("STANDARD I/O")
		.corners("INPUT / OUTPUT", "[01]")
		.line("stdin  = Process input")
		.line("stdout = Normal program output")
		.line("stderr = Diagnostic output")
		.print();

	println!("This message goes to stdout.");
	eprintln!("This message goes to stderr.");

	println!("Enter input, then press Ctrl+D (macOS/Linux):");

	let mut input = String::new();

	io::stdin()
		.read_to_string(&mut input)
		.expect("Failed to read stdin");

	println!("Received:\n{input}");
}

// ============================================================
//  3. ANSI COLOR DEMONSTRATION
// ============================================================

fn demo_colors() {
	use colors::*;

	SectionHeader::new("ANSI COLORS")
		.corners("PRESENTATION", "[02]")
		.line("Terminal styling using ANSI escape sequences")
		.line("Independent of the logging framework")
		.print();

	if !supports_color() {
		println!("ANSI colors disabled.");
		return;
	}

	println!("{BOLD}BOLD TEXT{RESET}");
	println!("{DIM}DIM TEXT{RESET}");

	println!("{CYAN}CYAN TEXT{RESET}");
	println!("{GREEN}GREEN TEXT{RESET}");
	println!("{YELLOW}YELLOW TEXT{RESET}");
	println!("{RED}RED TEXT{RESET}");
	println!("{MAGENTA}MAGENTA TEXT{RESET}");

	println!("\n{BOLD}{CYAN}COMBINED FORMATTING{RESET}");
	println!("{BOLD}{GREEN}SUCCESS{RESET}: Operation completed.");
	println!("{BOLD}{YELLOW}WARNING{RESET}: Something needs attention.");
	println!("{BOLD}{RED}ERROR{RESET}: Something failed.");
}

// ============================================================
//  4. TRACING SUBSCRIBER CONFIGURATION
// ============================================================

use std::fmt;
use tracing::Event;
use tracing_subscriber::{
	fmt::{
		FmtContext,
		format::{FormatEvent, FormatFields, Writer},
	},
	registry::LookupSpan,
};

fn init_tracing() {
    use tracing_subscriber::EnvFilter;

    let filter =
        EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("trace"));

    tracing_subscriber::fmt()
        .event_format(SourceFormatter)
        .fmt_fields(tracing_subscriber::fmt::format::DefaultFields::new())
        .with_env_filter(filter)
        .with_writer(io::stderr)
        .init();
}

struct SourceFormatter;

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
		use colors::*;

		let metadata = event.metadata();
		let color = supports_stderr_color();

		let reset = if color { RESET } else { "" };
		let dim = if color { DIM } else { "" };
		let bold = if color { BOLD } else { "" };

		let level_color = if color {
			match *metadata.level() {
				tracing::Level::TRACE => MAGENTA,
				tracing::Level::DEBUG => CYAN,
				tracing::Level::INFO => GREEN,
				tracing::Level::WARN => YELLOW,
				tracing::Level::ERROR => RED,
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
// ============================================================
//  5. LOGGING LEVELS AND STRUCTURED EVENTS
// ============================================================

fn demo_tracing() {
	SectionHeader::new("TRACING")
		.corners("LOGGING", "[03]")
		.line("TRACE / DEBUG / INFO / WARN / ERROR")
		.line("Structured events and metadata")
		.print();

	tracing::trace!("Detailed execution information");

	tracing::debug!("Configuration loaded");

	tracing::info!("Application initialized");

	tracing::warn!("Optional configuration missing");

	tracing::error!("Example error event");

	// Structured fields.
	tracing::info!(
		component = "runtime",
		version = "0.1.0",
		initialized = true,
		"Runtime information"
	);

	// Error context.
	let error = "Example database connection failure";

	tracing::error!(
			error = %error,
			retryable = true,
			"Database operation failed"
	);
}

// ============================================================
//  6. SPANS AND EXECUTION CONTEXT
// ============================================================

#[tracing::instrument(fields(component = "demo"))]
fn demo_span(request_id: u64) {
	tracing::info!("Request received");

	tracing::debug!("Validating request");

	tracing::info!(status = "success", "Request processed");
}

fn demo_spans() {
	SectionHeader::new("EXECUTION CONTEXT")
		.corners("INSTRUMENTATION", "[04]")
		.line("Spans and request lifecycle")
		.print();

	demo_span(42);
}

// ============================================================
//  7. APPLICATION ENTRY POINT
// ============================================================

fn main() {
	init_tracing();

	tracing::info!("Starting demonstration");

	SectionHeader::new("APPLICATION")
		.corners("ESTATE", "v0.1.0")
		.line("Rust I/O and logging laboratory")
		.line("Terminal presentation / instrumentation")
		.print();

	demo_colors();
	demo_tracing();
	demo_spans();

	tracing::info!("Demonstration completed");

	demo_io();
}
