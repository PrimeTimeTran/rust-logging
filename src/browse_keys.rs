use std::io::{self, IsTerminal, Write};

use crossterm::{
	cursor::{Hide, MoveTo, Show},
	event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
	execute, queue,
	style::{Attribute, Print, SetAttribute},
	terminal::{
		self, Clear, ClearType, DisableLineWrap, EnableLineWrap, EnterAlternateScreen,
		LeaveAlternateScreen,
	},
};

use crate::browser::Browser;

/// Puts the terminal in single-key mode on its own screen, and restores it when
/// dropped, even after an error or panic.
struct KeyMode;

impl KeyMode {
	fn enter() -> io::Result<Self> {
		terminal::enable_raw_mode()?;
		let mode = Self;
		execute!(io::stdout(), EnterAlternateScreen, DisableLineWrap, Hide)?;
		Ok(mode)
	}
}

impl Drop for KeyMode {
	fn drop(&mut self) {
		let _ = execute!(io::stdout(), Show, EnableLineWrap, LeaveAlternateScreen);
		let _ = terminal::disable_raw_mode();
	}
}

/// Moves through spans with the arrow keys until `q` or Esc.
pub fn browse(browser: &mut Browser) -> io::Result<()> {
	if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
		return Err(io::Error::other("browse needs a terminal"));
	}
	let _mode = KeyMode::enter()?;

	let mut selected = 0;
	// The selection in each containing span, to return to on the way back up.
	let mut above = Vec::new();
	loop {
		let spans = browser.spans();
		draw(browser, &spans, selected)?;

		let Event::Key(key) = event::read()? else {
			continue; // e.g. a resize: just redraw
		};
		if key.kind == KeyEventKind::Release {
			continue;
		}
		match key.code {
			KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
			KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return Ok(()),
			KeyCode::Up => selected = selected.saturating_sub(1),
			KeyCode::Down if selected + 1 < spans.len() => selected += 1,
			KeyCode::Right | KeyCode::Enter if browser.down(selected + 1) => {
				above.push(selected);
				selected = 0;
			}
			KeyCode::Left | KeyCode::Backspace if browser.up() => {
				selected = above.pop().unwrap_or(0);
			}
			_ => {}
		}
	}
}

fn draw(browser: &Browser, spans: &[String], selected: usize) -> io::Result<()> {
	let height = usize::from(terminal::size()?.1);
	// Up to half the screen for spans, scrolled to keep the selection visible.
	let visible = (height / 2).max(1);
	let first = (selected + 1).saturating_sub(visible);

	let mut lines = vec![
		"up/down select   right enter   left go back   q quit".to_owned(),
		browser.path(),
	];
	let highlighted = lines.len() + selected - first;
	lines.extend(spans.iter().skip(first).take(visible).cloned());
	if spans.is_empty() {
		lines.push("  no spans here".into());
	}
	lines.push(String::new());
	// The highlighted span's events, or this span's own when it has no children.
	lines.extend(browser.events((!spans.is_empty()).then_some(selected + 1)));

	let mut out = io::stdout().lock();
	queue!(out, Clear(ClearType::All))?;
	for (row, line) in lines.iter().take(height).enumerate() {
		// Newlines or colour codes in a message would break the layout.
		let line = line.replace(char::is_control, " ");
		let highlight = row == highlighted && !spans.is_empty();
		queue!(out, MoveTo(0, row as u16))?;
		if highlight {
			queue!(out, SetAttribute(Attribute::Reverse))?;
		}
		queue!(out, Print(line), SetAttribute(Attribute::Reset))?;
	}
	out.flush()
}
