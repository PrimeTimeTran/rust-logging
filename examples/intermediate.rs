#![allow(warnings)]
#![warn(unused)]

use logger::format::*;
use logger::init::*;
use logger::preset::*;
use logger::section_header::SectionHeader;

// ============================================================
//  APPLICATION ENTRY POINT
// ============================================================

// cargo run --example intermediate -- development
// cargo run --example intermediate -- compact
// cargo run --example intermediate -- production
// cargo run --example intermediate -- minimal
// cargo run --example intermediate -- custom

// for preset in development production custom minimal icon compact; do
	// echo "\n========== $preset =========="
	// cargo run -q --example intermediate -- "$preset"
// done
fn main() {
	let preset = std::env::args()
		.nth(1)
		.unwrap_or_else(|| "development".to_string());

	let config = match preset.as_str() {
		"development" => FormatConfig::development(),
		"compact" => FormatConfig::compact(),
		"production" => FormatConfig::production(),
		"minimal" => FormatConfig::minimal(),
		"icon" => FormatConfig::icon(),
		"custom" => FormatConfig {
			timestamp: TimestampFormat::DateTime,
			level: LevelFormat::Padded,
			target: TargetFormat::Full,
			source: SourceFormat::Relative,
			colors: true,
		},
		_ => {
			eprintln!("Unknown format: {preset}");
			eprintln!("Available: development, compact, production, minimal, custom");
			return;
		}
	};

	let _recorder = init_tracing_with(config);

	tracing::info!(
		component = "intermediate",
		status = "success",
		"Logger initialized with {preset} formatting"
	);

	SectionHeader::new("INTERMEDIATE LOGGER")
		.corners("ESTATE", "v0.1.0")
		.line("Configurable formatting laboratory")
		.line("Timestamps / levels / targets / source paths / colors")
		.line(format!("Active format: {preset}"))
		.print();

	// --------------------------------------------------------
	//  1. TRACE — Detailed execution
	// --------------------------------------------------------

	tracing::trace!(
		component = "runtime",
		request_id = 1001,
		"Entering request processing pipeline"
	);

	// --------------------------------------------------------
	//  2. DEBUG — Diagnostic information
	// --------------------------------------------------------

	tracing::debug!(
		component = "configuration",
		loaded_files = 4,
		"Configuration files loaded and inspected"
	);

	// --------------------------------------------------------
	//  3. INFO — Normal application activity
	// --------------------------------------------------------

	tracing::info!(
		component = "server",
		port = 8080,
		status = "success",
		"HTTP server started successfully"
	);

	// --------------------------------------------------------
	//  4. WARN — Recoverable problem
	// --------------------------------------------------------

	tracing::warn!(
		component = "cache",
		role = "support",
		status = "warning",
		"Cache provider unavailable; using fallback storage"
	);

	// --------------------------------------------------------
	//  5. ERROR — Failed operation
	// --------------------------------------------------------

	tracing::error!(
		component = "database",
		role = "guard",
		status = "error",
		"Database connection could not be established"
	);

	// --------------------------------------------------------
	//  6. MARK — Important timeline events
	// --------------------------------------------------------

	tracing::info!(
		component = "runtime",
		mark = true,
		role = "focus",
		"Application entered operational state"
	);

	tracing::warn!(
		component = "runtime",
		mark = true,
		"Degraded operating mode activated"
	);

	// --------------------------------------------------------
	//  7. SEMANTIC ROLES — Independent of severity
	// --------------------------------------------------------

	tracing::trace!(
		component = "security",
		role = "guard",
		"Checking request permissions"
	);

	tracing::debug!(
		component = "storage",
		role = "support",
		"Preparing backup storage provider"
	);

	tracing::info!(
		component = "runtime",
		role = "focus",
		"Primary execution handler ready"
	);

	// --------------------------------------------------------
	//  8. STRUCTURED EVENT DATA — HTTP STATUS CODES
	// --------------------------------------------------------

	tracing::info!(
		component = "http",
		method = "GET",
		path = "/api/health",
		status_code = 100,
		duration_ms = 2,
		"HTTP request continued"
	);

	tracing::info!(
		component = "http",
		method = "GET",
		path = "/api/health",
		status_code = 200,
		duration_ms = 12,
		"HTTP request completed"
	);

	tracing::info!(
		component = "http",
		method = "GET",
		path = "/api/old-resource",
		status_code = 301,
		duration_ms = 8,
		"HTTP resource redirected"
	);

	tracing::warn!(
		component = "http",
		method = "GET",
		path = "/api/missing",
		status_code = 404,
		duration_ms = 5,
		"HTTP resource not found"
	);

	tracing::error!(
		component = "http",
		method = "POST",
		path = "/api/users",
		status_code = 500,
		duration_ms = 120,
		"HTTP server encountered an internal error"
	);

	// --------------------------------------------------------
	//  9. COMPLETION
	// --------------------------------------------------------

	tracing::info!(
		component = "intermediate",
		status = "success",
		"Demonstration completed"
	);
}
