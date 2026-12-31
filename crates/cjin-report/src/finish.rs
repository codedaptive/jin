use super::Report;

pub fn exit_code(report: &Report) -> i32 {
    if has_failure(report) {
        return 1;
    }
    if report.faults_outrank() || report.shown_refusal().is_some() {
        return 4;
    }
    if report.told || report.remaining > 0 || report.total_unknown || report.bound_left_unknown || report.unkept_line.is_some() {
        return 5;
    }
    if report.faults.is_empty() { 0 } else { 4 }
}

fn has_failure(report: &Report) -> bool {
    report.disputed_receipt
        || report.ran.iter().any(|r| crate::failed::failed(&r.outcome))
        || report.answered.iter().any(|(_, a)| crate::failed::failed(&a.outcome))
}
