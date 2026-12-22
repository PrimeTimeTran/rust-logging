use crate::colors::*;
use crate::section_header::SectionHeader;

#[tracing::instrument]
pub fn demo_tracing() {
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

	tracing::debug!(allocation_bytes = 4096, "Allocated runtime buffer");

	tracing::info!(duration_ms = 42, "Runtime initialization completed");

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
	tracing::trace!(
		status = "success",
		"Database event"
	);
}
