// ============================================================
//  6. SPANS AND EXECUTION CONTEXT
// ============================================================

#[tracing::instrument(fields(component = "demo"))]
pub fn demo_span(request_id: u64) {
	tracing::info!(request_id = request_id, status = "success", "Request received");
	
	tracing::debug!("Validating request");
	tracing::info!("Request processed");
}
