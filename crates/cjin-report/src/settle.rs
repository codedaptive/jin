use super::{finish::exit_code, Report, ToolFault};

pub fn settle(report: &mut Report, tracer_fault: bool) -> i32 {
    if report.refusal.is_some() || tracer_fault {
        report.fault.get_or_insert_with(ToolFault::internal);
    }
    report.exit = exit_code(report, tracer_fault);
    report.exit
}
