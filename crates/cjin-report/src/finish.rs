use super::Report;

pub fn exit_code(report: &Report) -> i32 {
    let stopped = report.remaining > 0 || report.total_unknown || report.unkept_receipt;
    if report.disputed_receipt
        || report.ran.iter().any(|r| crate::failed::failed(&r.outcome))
        || report.answered.iter().any(|(_, a)| crate::failed::failed(&a.outcome))
    {
        1
    } else if report.faults_outrank() || report.refusal.is_some() || (!stopped && !report.faults.is_empty()) {
        4
    } else if stopped {
        5
    } else {
        0
    }
}
