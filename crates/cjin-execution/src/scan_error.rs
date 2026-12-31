use cjin_tracer::Traced;

pub(crate) fn scan_error(run: &Traced, scans: Result<(), String>) -> Option<String> {
    scans.err().map(|error| {
        if run.code.is_none() && !run.why.is_empty() {
            format!("{} before pytest could finish recording: {error}", run.why)
        } else {
            error
        }
    })
}
