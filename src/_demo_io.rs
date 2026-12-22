use std::io::{self, IsTerminal, Write};

use crate::_demo_span::demo_span;
use crate::repl::{CommandResult, Next, Repl};
use crate::section_header::SectionHeader;

/// What the demo commands remember between lines.
#[derive(Default)]
struct Session {
	requests: u64,
}

pub fn demo_io() -> io::Result<()> {
	SectionHeader::new("STANDARD I/O")
		.corners("INPUT / OUTPUT", "[01]")
		.line("stdin  = Commands, typed or piped")
		.line("stdout = Command results")
		.line("stderr = Logs")
		.line("Type `help` to list the commands")
		.print();

	let prompt = if io::stdin().is_terminal() { "> " } else { "" };

	Repl::new(Session::default())
		.prompt(prompt)
		.command("echo", "Print text to stdout", echo)
		.command("log", "Log an event: log <level> <message>", log)
		.command("request", "Run a demo request inside a span", request)
		.run(io::stdin().lock(), io::stdout())?;
	Ok(())
}

fn echo(_: &mut Session, args: &str, out: &mut dyn Write) -> CommandResult {
	writeln!(out, "{args}")?;
	Ok(Next::Continue)
}

fn log(_: &mut Session, args: &str, _: &mut dyn Write) -> CommandResult {
	let (level, message) = args.split_once(' ').unwrap_or((args, ""));
	match level {
		"trace" => tracing::trace!("{message}"),
		"debug" => tracing::debug!("{message}"),
		"info" => tracing::info!("{message}"),
		"warn" => tracing::warn!("{message}"),
		"error" => tracing::error!("{message}"),
		_ => return Err("usage: log <trace|debug|info|warn|error> <message>".into()),
	}
	Ok(Next::Continue)
}

fn request(session: &mut Session, _: &str, out: &mut dyn Write) -> CommandResult {
	session.requests += 1;
	demo_span(session.requests);
	writeln!(out, "request {} done", session.requests)?;
	Ok(Next::Continue)
}
