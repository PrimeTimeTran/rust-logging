//! The names most apps need, in one import:
//!
//! ```no_run
//! use logger::prelude::*;
//!
//! let _recorder = init_tracing_with(FormatConfig::compact());
//! info!(port = 8080, "server started");
//! ```

// Start logging.
pub use crate::init::{init_tracing, init_tracing_with};
pub use crate::recorder::Recorder;

// Choose how lines look.
pub use crate::format::{FormatConfig, LevelFormat, SourceFormat, TargetFormat, TimestampFormat};

// Print a title box.
pub use crate::section_header::SectionHeader;

// Write logs. `#[instrument]` is left out: it only works if the app
// has `tracing` in its own Cargo.toml.
pub use tracing::{debug, error, info, trace, warn};
