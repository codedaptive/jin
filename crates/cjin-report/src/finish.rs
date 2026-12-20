use super::Report;

pub fn exit_code(report: &Report) -> i32 {
    if report.disputed_receipt
        || report.build_failed
        || report.ran.iter().any(|r| !matches!(r.outcome.as_str(), "pass" | "skipped"))
        || report.answered.iter().any(|(_, a)| !matches!(a.outcome.as_str(), "pass" | "skipped"))
    {
        1
    } else if !report.faults.is_empty() || report.refusal.is_some() {
        4
    } else if report.remaining > 0 || report.stopped || (report.total_unknown && !report.plan) || report.unkept_receipt {
        5
    } else {
        0
    }
}
