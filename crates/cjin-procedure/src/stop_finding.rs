use crate::wide_reason::TING;
use cjin_report::Report;

pub(crate) fn stop_finding(result: Result<(), String>, report: &mut Report) -> Result<usize, String> {
    match result {
        Err(error) if cjin_runner::ended_by_stop(&error) => {
            report.findings.push(error.strip_prefix(TING).unwrap_or(&error).to_owned());
            report.total_unknown = true;
            Ok(1)
        }
        other => other.map(|()| 0),
    }
}
