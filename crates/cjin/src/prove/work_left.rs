use super::{bound::Bound, repeat_line::repeat_line, ProveArgs};
use cjin_cases::ToolFault;
use cjin_report::Report;

pub(super) fn work_left(report: &mut Report, cause: String, args: &ProveArgs, bound: &Bound, stopped: usize) {
    bound.told(stopped, report);
    report.findings.push(cause);
    report.exit = cjin_report::finish::exit_code(report);
    match report.exit {
        1 => {}
        4 => {
            if report.faults.is_empty() {
                report.add_fault(ToolFault::internal());
            }
        }
        _ => {
            report.exit = 5;
            if let Some(line) = repeat_line(args, report) {
                report.findings.push(line);
            }
        }
    }
}
