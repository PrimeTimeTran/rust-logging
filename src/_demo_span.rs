// ============================================================
//  6. SPANS AND EXECUTION CONTEXT
// ============================================================

#[tracing::instrument(fields(component = "demo"))]
pub fn demo_span(request_id: u64) {
	tracing::trace!(
		request_id,
		status = "trace",
		"Entering request processing pipeline"
	);

	tracing::debug!(
		request_id,
		status = "debug",
		"Request headers and metadata inspected"
	);

	tracing::info!(
		request_id,
		status = "info",
		"Request accepted for processing"
	);

	tracing::warn!(
		request_id,
		status = "warn",
		"Request is missing an optional header"
	);

	tracing::error!(
		request_id,
		status = "error",
		"Request processing failed: database unavailable"
	);

	tracing::info!(
		request_id,
		status = "mark",
		"Request processing milestone reached"
	);

	tracing::info!(
		request_id,
		status = "focus",
		"Request assigned to primary handler"
	);

	tracing::info!(
		request_id,
		status = "success",
		"Request completed successfully"
	);

	tracing::info!(
		request_id,
		status = "guard",
		"Authentication policy enforced"
	);

	tracing::info!(
		request_id,
		status = "support",
		"Fallback service registered"
	);
}
