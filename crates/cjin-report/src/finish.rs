//! The exit code of a proof.
use super::Report;

/// The exit code of `report`: 4 when the tracer failed, 3 when Jin refused, 1 when a test did not pass, 5 when tests
/// are left to run (the same command runs them), else 0. A failure or a refusal outranks 5 (ruling 49).
pub fn exit_code(report: &Report, tracer_fault: bool) -> i32 {
    if tracer_fault {
        4
    } else if report.refusal.is_some() {
        3
    } else if report.ran.iter().any(|r| r.outcome != "pass") || report.answered.iter().any(|(_, a)| a.outcome != "pass") {
        1
    } else if report.remaining > 0 {
        5
    } else {
        0
    }
}
