#![allow(warnings)]
#![warn(unused)]

use std::io::{self};

use logger::_demo_colors::*;
use logger::_demo_spans::*;
use logger::_demo_io::*;
use logger::_demo_tracing::*;

use logger::init::*;
use logger::section_header::SectionHeader;
use logger::source_formatter::*;

// ============================================================
//  7. APPLICATION ENTRY POINT
// ============================================================

fn main() -> io::Result<()> {
	let recorder = init_tracing();

	tracing::info!("Starting demonstration");

	SectionHeader::new("APPLICATION")
		.corners("ESTATE", "v0.1.0")
		.line("Rust I/O and logging laboratory")
		.line("Terminal presentation / instrumentation")
		.print();

	demo_colors();
	demo_tracing();
	demo_spans();

	tracing::info!("Demonstration completed");
	demo_io(recorder)
}
