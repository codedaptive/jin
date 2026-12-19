pub(crate) fn scan_fault(program: &str, run: &cjin_tracer::Traced, error: &str) -> String {
    if run.code.is_none() && !run.why.is_empty() {
        format!("{program} ({} before pytest could finish recording: {error})", run.why)
    } else {
        format!("{program} ({error})")
    }
}
