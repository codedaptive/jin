use super::Report;

pub fn exit_code(report: &Report, tracer_fault: bool) -> i32 {
    if tracer_fault {
        4
    } else if report.refusal.is_some() {
        3
    } else if report.ran.iter().any(|r| !matches!(r.outcome.as_str(), "pass" | "skipped")) || report.answered.iter().any(|(_, a)| !matches!(a.outcome.as_str(), "pass" | "skipped")) {
        1
    } else if report.remaining > 0 {
        5
    } else {
        0
    }
}
