use crate::format::FormatConfig;

#[derive(Debug, Clone, Copy)]
pub enum FormatPreset {
	Compact,
	Development,
	Icon,
	Minimal,
	Production,
}

impl From<FormatPreset> for FormatConfig {
	fn from(preset: FormatPreset) -> Self {
		match preset {
			FormatPreset::Compact => Self::compact(),
			FormatPreset::Development => Self::development(),
			FormatPreset::Icon => Self::icon(),
			FormatPreset::Minimal => Self::minimal(),
			FormatPreset::Production => Self::production(),
		}
	}
}
