use crate::format::FormatConfig;

#[derive(Debug, Clone, Copy)]
pub enum FormatPreset {
	Development,
	Compact,
	Production,
	Minimal,
}

impl From<FormatPreset> for FormatConfig {
	fn from(preset: FormatPreset) -> Self {
		match preset {
			FormatPreset::Development => Self::development(),
			FormatPreset::Compact => Self::compact(),
			FormatPreset::Production => Self::production(),
			FormatPreset::Minimal => Self::minimal(),
		}
	}
}
