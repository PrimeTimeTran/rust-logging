use std::io::{self, IsTerminal, Write};

use crate::_demo_span::demo_span;
use crate::browse_keys;
use crate::browser::Browser;
use crate::recorder::Recorder;
use crate::repl::{CommandResult, Next, Repl};
use crate::section_header::SectionHeader;

/// What the demo commands remember between lines.
struct Session {
	browser: Browser,
	requests: u64,
}

pub fn demo_io(recorder: Recorder) -> io::Result<()> {
	SectionHeader::new("STANDARD I/O")
		.corners("INPUT / OUTPUT", "[01]")
		.line("stdin  = Commands, typed or piped")
		.line("stdout = Command results")
		.line("stderr = Logs")
		.line("Type `help` to list the commands")
		.print();

	let prompt = if io::stdin().is_terminal() { "> " } else { "" };

	let session = Session {
		browser: Browser::new(recorder),
		requests: 0,
	};

	Repl::new(session)
		.prompt(prompt)
		.command("echo", "Print text to stdout", echo)
		.command("log", "Log an event: log <level> <message>", log)
		.command("request", "Run a demo request inside a span", request)
		.command("browse", "Move through spans with the arrow keys", browse)
		.command("ls", "List the spans here", ls)
		.command("down", "Enter a span from the list: down <number>", down)
		.command("up", "Go back to the containing span", up)
		.command("show", "Show this span and its events", show)
		.command("stats", "Count spans and events since the start", stats)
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

fn browse(session: &mut Session, _: &str, _: &mut dyn Write) -> CommandResult {
	browse_keys::browse(&mut session.browser)?;
	Ok(Next::Continue)
}

fn ls(session: &mut Session, _: &str, out: &mut dyn Write) -> CommandResult {
	session.browser.list(out)?;
	Ok(Next::Continue)
}

fn down(session: &mut Session, args: &str, out: &mut dyn Write) -> CommandResult {
	let n = args.parse().map_err(|_| "usage: down <number>, see `ls`")?;
	if !session.browser.down(n) {
		return Err(format!("no span {n} here, see `ls`").into());
	}
	writeln!(out, "{}", session.browser.path())?;
	Ok(Next::Continue)
}

fn up(session: &mut Session, _: &str, out: &mut dyn Write) -> CommandResult {
	if !session.browser.up() {
		return Err("already at the top".into());
	}
	writeln!(out, "{}", session.browser.path())?;
	Ok(Next::Continue)
}

fn show(session: &mut Session, _: &str, out: &mut dyn Write) -> CommandResult {
	session.browser.show(out)?;
	Ok(Next::Continue)
}

fn stats(session: &mut Session, _: &str, out: &mut dyn Write) -> CommandResult {
	session.browser.stats(out)?;
	Ok(Next::Continue)
}
