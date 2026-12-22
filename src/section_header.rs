use crate::colors::*;
use crate::r#function::*;

pub struct SectionHeader {
	title: String,
	left: String,
	right: String,
	lines: Vec<String>,
}

impl SectionHeader {
	pub fn new(title: impl Into<String>) -> Self {
		Self {
			title: title.into(),
			left: String::new(),
			right: String::new(),
			lines: Vec::new(),
		}
	}

	// Top-row corner labels.
	pub fn corners(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
		self.left = left.into();
		self.right = right.into();
		self
	}

	// Additional header rows.
	pub fn line(mut self, text: impl Into<String>) -> Self {
		self.lines.push(text.into());
		self
	}

	pub fn print(self) {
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
