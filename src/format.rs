#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelFormat {
	None,
	Compact,  // T, D, I, W, E
	Icon,     // 💠, ◆, ●, ▲, ✖
	Standard, // TRACE, DEBUG, INFO, WARN, ERROR
	Padded,   //  INFO,  WARN
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFormat {
	None,
	File,     // _demo_span.rs
	FileLine, // _demo_span.rs:55
	Relative, // crates/logger/src/_demo_span.rs:55
	Absolute, // /Users/.../crates/logger/src/_demo_span.rs:55
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetFormat {
	None,
	Short, // logger
	Full,  // logger::_demo_span
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimestampFormat {
	None,
	Time,       // 21:30:37
	DateTime,   // 2026-12-21 21:30:37
	Iso8601,    // 2026-12-21T21:30:37.348913
	UnixMillis, // Unix timestamp in milliseconds
}

#[derive(Debug, Clone)]
pub struct FormatConfig {
	pub timestamp: TimestampFormat,
	pub level: LevelFormat,
	pub target: TargetFormat,
	pub source: SourceFormat,
	pub colors: bool,
}

impl FormatConfig {
	pub fn development() -> Self {
		Self {
			timestamp: TimestampFormat::Iso8601,
			level: LevelFormat::Padded,
			target: TargetFormat::Full,
			source: SourceFormat::Absolute,
			colors: true,
		}
	}

	pub fn compact() -> Self {
		Self {
			timestamp: TimestampFormat::Time,
			level: LevelFormat::Compact,
			target: TargetFormat::None,
			source: SourceFormat::FileLine,
			colors: true,
		}
	}

	pub fn icon() -> Self {
		Self {
			timestamp: TimestampFormat::Time,
			level: LevelFormat::Icon,
			target: TargetFormat::None,
			source: SourceFormat::FileLine,
			colors: true,
		}
	}

	pub fn production() -> Self {
		Self {
			timestamp: TimestampFormat::Iso8601,
			level: LevelFormat::Standard,
			target: TargetFormat::Short,
			source: SourceFormat::None,
			colors: true,
		}
	}

	pub fn minimal() -> Self {
		Self {
			timestamp: TimestampFormat::None,
			level: LevelFormat::Standard,
			target: TargetFormat::None,
			source: SourceFormat::None,
			colors: true,
		}
	}
}
