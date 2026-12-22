use std::{
	error::Error,
	io::{self, BufRead, Write},
};

/// What the loop does after a command.
#[derive(Debug, PartialEq, Eq)]
pub enum Next {
	Continue,
	Quit,
}

pub type CommandResult = Result<Next, Box<dyn Error>>;

/// Gets the REPL's state, the text after the command name, and where to print.
pub type Handler<S> = fn(&mut S, &str, &mut dyn Write) -> CommandResult;

struct Command<S> {
	name: &'static str,
	help: &'static str,
	run: Handler<S>,
}

/// Reads a line, runs the matching command, repeats.
///
/// `S` is whatever the commands need to remember between lines. The loop never
/// looks inside it.
pub struct Repl<S> {
	state: S,
	commands: Vec<Command<S>>,
	prompt: String,
}

impl<S> Repl<S> {
	pub fn new(state: S) -> Self {
		Self {
			state,
			commands: Vec::new(),
			prompt: String::new(),
		}
	}

	/// Shown before each line. Leave it unset when input is piped.
	pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
		self.prompt = prompt.into();
		self
	}

	pub fn command(mut self, name: &'static str, help: &'static str, run: Handler<S>) -> Self {
		self.commands.push(Command { name, help, run });
		self
	}

	/// Runs until `quit` or end of input, then hands the state back. A failing
	/// command prints its error and the loop carries on.
	pub fn run(mut self, input: impl BufRead, mut out: impl Write) -> io::Result<S> {
		let mut lines = input.lines();
		loop {
			write!(out, "{}", self.prompt)?;
			out.flush()?;

			let Some(line) = lines.next().transpose()? else {
				break;
			};
			match self.execute(line.trim(), &mut out) {
				Ok(Next::Continue) => {}
				Ok(Next::Quit) => break,
				Err(error) => writeln!(out, "error: {error}")?,
			}
		}
		Ok(self.state)
	}

	fn execute(&mut self, line: &str, out: &mut dyn Write) -> CommandResult {
		let (name, args) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
		match name {
			"" => Ok(Next::Continue),
			"quit" | "exit" => Ok(Next::Quit),
			"help" => {
				for command in &self.commands {
					writeln!(out, "  {:<8} {}", command.name, command.help)?;
				}
				writeln!(out, "  {:<8} Show this list", "help")?;
				writeln!(out, "  {:<8} Leave (or Ctrl+D)", "quit")?;
				Ok(Next::Continue)
			}
			_ => match self.commands.iter().find(|command| command.name == name) {
				Some(command) => (command.run)(&mut self.state, args.trim(), out),
				None => Err(format!("unknown command `{name}`, try `help`").into()),
			},
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn run(input: &str) -> (Vec<String>, String) {
		let mut out = Vec::new();
		let state = Repl::new(Vec::new())
			.command("add", "Remember some text", |items, args, out| {
				if args.is_empty() {
					return Err("nothing to add".into());
				}
				items.push(args.to_owned());
				writeln!(out, "{} items", items.len())?;
				Ok(Next::Continue)
			})
			.run(input.as_bytes(), &mut out)
			.unwrap();
		(state, String::from_utf8(out).unwrap())
	}

	#[test]
	fn state_persists_and_args_are_trimmed() {
		let (items, out) = run("add one\n\n  add   two words  \n");
		assert_eq!(items, ["one", "two words"]);
		assert_eq!(out, "1 items\n2 items\n");
	}

	#[test]
	fn errors_do_not_stop_the_loop() {
		let (items, out) = run("nope\nadd\nadd one\n");
		assert_eq!(items, ["one"]);
		assert!(out.contains("unknown command `nope`") && out.contains("nothing to add"));
	}

	#[test]
	fn quit_stops_before_later_lines() {
		assert!(run("quit\nadd one\n").0.is_empty());
	}

	#[test]
	fn help_lists_commands() {
		assert!(run("help\n").1.contains("Remember some text"));
	}
}
