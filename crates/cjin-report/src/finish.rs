use super::Report;

pub fn exit_code(report: &Report) -> i32 {
    if report.disputed_receipt
        || report.ran.iter().any(|r| crate::failed::failed(&r.outcome))
        || report.answered.iter().any(|(_, a)| crate::failed::failed(&a.outcome))
    {
        1
    } else if !report.faults.is_empty() || report.refusal.is_some() {
        4
    } else if report.remaining > 0 || report.total_unknown || report.unkept_receipt {
        5
    } else {
        0
    }
}
