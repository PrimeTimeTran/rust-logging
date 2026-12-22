
use crate::colors::*;
use crate::section_header::{SectionHeader};
use crate::source_formatter::*;
use crate::r#function::*;

// ============================================================
//  3. ANSI COLOR DEMONSTRATION
// ============================================================

pub fn demo_colors() {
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
