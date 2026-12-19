use super::Report;

pub fn exit_code(report: &Report, tracer_fault: bool) -> i32 {
    if tracer_fault {
        4
    } else if report.refusal.is_some() {
        3
    } else if report.ran.iter().any(|r| r.outcome != "pass") || report.answered.iter().any(|(_, a)| a.outcome != "pass") {
        1
    } else if report.fault.is_some() {
        4
    } else if report.remaining > 0 {
        5
    } else {
        0
    }
}
