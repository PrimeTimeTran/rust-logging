#![warn(unused)]

use std::{
	fmt,
	io::{self, IsTerminal, Read},
	path::{Path, PathBuf},
};

use tracing::Event;
use tracing_subscriber::{
	fmt::{
		FmtContext,
		format::{FormatEvent, FormatFields, Writer},
	},
	registry::LookupSpan,
};

// ============================================================
//  0. TERMINAL PRESENTATION
// ============================================================

pub mod colors {
	// Reset and formatting
	pub const RESET: &str = "\x1b[0m";
	pub const BOLD: &str = "\x1b[1m";
	pub const DIM: &str = "\x1b[2m";
	pub const UNDERLINE: &str = "\x1b[4m";

	// Raw ANSI colors
	pub const BLACK: &str = "\x1b[30m";
	pub const RED: &str = "\x1b[31m";
	pub const GREEN: &str = "\x1b[32m";
	pub const YELLOW: &str = "\x1b[33m";
	pub const BLUE: &str = "\x1b[34m";
	pub const MAGENTA: &str = "\x1b[35m";
	pub const CYAN: &str = "\x1b[36m";
	pub const WHITE: &str = "\x1b[37m";

	// Semantic colors
	pub const FOCUS: &str = CYAN;
	pub const SUCCESS: &str = GREEN;
	pub const INFO: &str = BLUE;
	pub const WARNING: &str = YELLOW;
	pub const ERROR: &str = RED;
	pub const TRACE: &str = MAGENTA;
	pub const DEBUG: &str = CYAN;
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
		use colors::*;

		let width = terminal_size::terminal_size()
			.map(|(terminal_size::Width(w), _)| w as usize)
			.unwrap_or(80);

		let inner = width.saturating_sub(4).max(16);
		let color = supports_color();

		let bold = if color { BOLD } else { "" };
		let dim = if color { DIM } else { "" };
		let focus = if color { FOCUS } else { "" };
		let reset = if color { RESET } else { "" };

		let border = format!("+{}+", "-".repeat(inner + 2));

		println!();
		println!("{dim}{border}{reset}");

		// Corner labels
		let left = &self.left;
		let right = &self.right;

		let available = inner.saturating_sub(left.len() + right.len());
		let padding = " ".repeat(available);

		println!("{dim}|{reset} {focus}{bold}{left}{reset}{padding}{dim}{right} |{reset}");

		// Title
		let title = &self.title;
		let title_padding = inner.saturating_sub(title.len());

		println!(
			"{dim}|{reset} {bold}{title}{reset}{} {dim}|{reset}",
			" ".repeat(title_padding)
		);

		// Additional header rows
		if !self.lines.is_empty() {
			println!("{dim}|{reset}{} {dim}|{reset}", " ".repeat(inner + 1));
		}

		for line in &self.lines {
			let padding = inner.saturating_sub(line.len());

			println!("{dim}|{reset} {line}{} {dim}|{reset}", " ".repeat(padding));
		}

		println!("{dim}{border}{reset}");
		println!();
	}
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

// ============================================================
//  5. LOGGING LEVELS AND STRUCTURED EVENTS
// ============================================================

// ============================================================
//  2. STANDARD I/O
// ============================================================

fn _demo_io() {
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
		.line("Raw ANSI palette and semantic color system")
		.print();

	if !supports_color() {
		println!("ANSI colors disabled.");
		return;
	}

	// --------------------------------------------------------
	// TEXT FORMATTING
	// --------------------------------------------------------

	println!("{BOLD}BOLD TEXT{RESET}");
	println!("{DIM}DIM TEXT{RESET}");
	println!("{UNDERLINE}UNDERLINED TEXT{RESET}");

	// --------------------------------------------------------
	// RAW ANSI COLORS
	// --------------------------------------------------------

	println!("\n{BOLD}RAW ANSI COLORS{RESET}");

	println!("{BLACK}BLACK{RESET}");
	println!("{RED}RED{RESET}");
	println!("{GREEN}GREEN{RESET}");
	println!("{YELLOW}YELLOW{RESET}");
	println!("{BLUE}BLUE{RESET}");
	println!("{MAGENTA}MAGENTA{RESET}");
	println!("{CYAN}CYAN{RESET}");
	println!("{WHITE}WHITE{RESET}");

	// --------------------------------------------------------
	// SEMANTIC COLORS
	// --------------------------------------------------------

	println!("\n{BOLD}SEMANTIC COLORS{RESET}");

	println!("{FOCUS}FOCUS{RESET}: Currently selected item.");
	println!("{SUCCESS}SUCCESS{RESET}: Operation completed successfully.");
	println!("{INFO}INFO{RESET}: Application initialized.");
	println!("{WARNING}WARNING{RESET}: Configuration file not found.");
	println!("{ERROR}ERROR{RESET}: Database connection failed.");
	println!("{TRACE}TRACE{RESET}: Entering internal execution path.");
	println!("{DEBUG}DEBUG{RESET}: Loaded configuration: debug=true.");

	// --------------------------------------------------------
	// COMBINED FORMATTING
	// --------------------------------------------------------

	println!("\n{BOLD}{FOCUS}COMBINED FORMATTING{RESET}");

	println!("{BOLD}{SUCCESS}SUCCESS{RESET}: Build completed.");
	println!("{BOLD}{WARNING}WARNING{RESET}: Deprecated configuration detected.");
	println!("{BOLD}{ERROR}ERROR{RESET}: Failed to initialize runtime.");
	println!("{DIM}{INFO}INFO{RESET}: Waiting for connections...");

	// --------------------------------------------------------
	// PRACTICAL APPLICATION EXAMPLES
	// --------------------------------------------------------

	println!("\n{BOLD}APPLICATION OUTPUT{RESET}");

	println!("{SUCCESS}✔{RESET} Configuration loaded");
	println!("{SUCCESS}✔{RESET} Database connected");
	println!("{SUCCESS}✔{RESET} Runtime initialized");

	println!("{FOCUS}→{RESET} Starting HTTP server...");
	println!("{INFO}ℹ{RESET} Listening on 127.0.0.1:8080");

	println!("{WARNING}⚠{RESET} Cache directory unavailable");
	println!("{ERROR}✖{RESET} Failed to load optional module");

	println!("{DIM}  [runtime] Initialization took 42ms{RESET}");
}

// ============================================================
//  4. TRACING SUBSCRIBER CONFIGURATION
// ============================================================

fn init_tracing() {
	use tracing_subscriber::EnvFilter;
	let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("trace"));
	tracing_subscriber::fmt()
		.event_format(SourceFormatter)
		.fmt_fields(tracing_subscriber::fmt::format::DefaultFields::new())
		.with_env_filter(filter)
		.with_writer(io::stderr)
		.init();
}


fn demo_tracing() {
	use colors::*;

	SectionHeader::new("TRACING")
		.corners("LOGGING", "[03]")
		.line("TRACE / DEBUG / INFO / WARN / ERROR")
		.line("Structured events, metadata, and semantic status")
		.print();

	// --------------------------------------------------------
	// 1. NATIVE LOGGING LEVELS
	// --------------------------------------------------------

	println!("{BOLD}NATIVE LOGGING LEVELS{RESET}");

	tracing::trace!("Detailed execution information");
	tracing::debug!("Configuration loaded");
	tracing::info!("Application initialized");
	tracing::warn!("Optional configuration missing");
	tracing::error!("Example error event");

	// --------------------------------------------------------
	// 2. SEMANTIC STATUS
	// --------------------------------------------------------

	println!("\n{BOLD}SEMANTIC STATUS{RESET}");

	tracing::info!(
		status = "success",
		component = "configuration",
		"Configuration loaded successfully"
	);

	tracing::info!(
		status = "success",
		component = "database",
		"Database connection established"
	);

	tracing::info!(
		status = "success",
		component = "runtime",
		"Runtime initialized"
	);

	// --------------------------------------------------------
	// 3. STRUCTURED FIELDS
	// --------------------------------------------------------

	println!("\n{BOLD}STRUCTURED EVENTS{RESET}");

	tracing::info!(
		component = "runtime",
		version = "0.1.0",
		initialized = true,
		threads = 4,
		"Runtime information"
	);

	tracing::debug!(
		config_path = "./config.toml",
		environment = "development",
		loaded = true,
		"Configuration details"
	);

	// --------------------------------------------------------
	// 4. WARNINGS AND RECOVERABLE CONDITIONS
	// --------------------------------------------------------

	println!("\n{BOLD}WARNINGS{RESET}");

	tracing::warn!(
		component = "cache",
		path = "./cache",
		fallback = "memory",
		"Cache directory unavailable; using memory fallback"
	);

	tracing::warn!(
		component = "configuration",
		option = "max_connections",
		default = 10,
		"Using default configuration value"
	);

	// --------------------------------------------------------
	// 5. ERROR CONTEXT
	// --------------------------------------------------------

	println!("\n{BOLD}ERROR CONTEXT{RESET}");

	let error = "Connection refused";

	tracing::error!(
		component = "database",
		error = %error,
		retryable = true,
		attempt = 3,
		"Database operation failed"
	);

	// --------------------------------------------------------
	// 6. EXECUTION DIAGNOSTICS
	// --------------------------------------------------------

	println!("\n{BOLD}EXECUTION DIAGNOSTICS{RESET}");

	tracing::trace!(
		function = "initialize_runtime",
		step = 1,
		"Entering runtime initialization"
	);

	tracing::debug!(
		allocation_bytes = 4096,
		"Allocated runtime buffer"
	);

	tracing::info!(
		duration_ms = 42,
		"Runtime initialization completed"
	);

	// --------------------------------------------------------
	// 7. EVENT TARGETS
	// --------------------------------------------------------

	println!("\n{BOLD}EVENT TARGETS{RESET}");

	tracing::info!(
		target: "estate::runtime",
		"Runtime event"
	);

	tracing::warn!(
		target: "estate::configuration",
		"Configuration event"
	);

	tracing::error!(
		target: "estate::database",
		"Database event"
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
	// demo_io();
}
