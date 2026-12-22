// ============================================================
//  0. TERMINAL PRESENTATION
// ============================================================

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
pub const ORANGE: &str = "\x1b[38;5;208m";
pub const BROWN: &str = "\x1b[38;5;130m";

// Semantic colors
pub const FOCUS: &str = CYAN;
pub const SUCCESS: &str = GREEN;
pub const INFO: &str = BLUE;
pub const WARNING: &str = YELLOW;
pub const ERROR: &str = RED;
pub const TRACE: &str = MAGENTA;
pub const DEBUG: &str = CYAN;

pub const GUARD: &str = BROWN;
pub const SUPPORT: &str = ORANGE;

pub struct ColorConfig {
	pub timestamp: &'static str,
	pub level_trace: &'static str,
	pub level_debug: &'static str,
	pub level_info: &'static str,
	pub level_warn: &'static str,
	pub level_error: &'static str,
	pub target: &'static str,
	pub source: &'static str,
	pub marker: &'static str,
	pub guard: &'static str,
	pub support: &'static str,
	pub focus: &'static str,
}
