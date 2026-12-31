use serde_json::json;

pub(super) fn show_fault(error: &str) -> String {
    let fault = super::problem_report::problem_report(cjin_report::Report::default(), error, true, false, crate::stop_said::stop_said)
        .ok()
        .and_then(|report| report.faults.first().map(cjin_cases::ToolFault::json));
    format!("{}\n", json!({"kind": "fault", "fault": fault}))
}
