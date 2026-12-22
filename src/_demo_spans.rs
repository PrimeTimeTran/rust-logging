use crate::_demo_span::*;
use crate::section_header::SectionHeader;

#[tracing::instrument]
pub fn demo_spans() {
	SectionHeader::new("EXECUTION CONTEXT")
		.corners("INSTRUMENTATION", "[04]")
		.line("Spans and request lifecycle")
		.print();

	demo_span(42);
}
