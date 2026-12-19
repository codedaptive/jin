pub use super::settle::settle;
use super::Report;

pub fn exit_code(report: &Report, _tracer_fault: bool) -> i32 {
    if report.ran.iter().any(|r| !matches!(r.outcome.as_str(), "pass" | "skipped")) || report.answered.iter().any(|(_, a)| !matches!(a.outcome.as_str(), "pass" | "skipped")) {
        1
    } else if report.fault.is_some() || report.refusal.is_some() {
        4
    } else if report.remaining > 0 {
        5
    } else {
        0
    }
}
