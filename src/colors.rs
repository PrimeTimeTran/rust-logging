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

// Semantic colors
pub const FOCUS: &str = CYAN;
pub const SUCCESS: &str = GREEN;
pub const INFO: &str = BLUE;
pub const WARNING: &str = YELLOW;
pub const ERROR: &str = RED;
pub const TRACE: &str = MAGENTA;
pub const DEBUG: &str = CYAN;
