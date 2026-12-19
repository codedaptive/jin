use crate::wide_reason::TING;
use cjin_report::Report;

pub(crate) fn stop_finding(result: Result<(), String>, report: &mut Report) -> Result<(), String> {
    match result {
        Err(error) if !error.starts_with(TING) && cjin_runner::ended_by_stop(&error) => {
            report.findings.push(error);
            report.total_unknown = true;
            Ok(())
        }
        other => other,
    }
}
