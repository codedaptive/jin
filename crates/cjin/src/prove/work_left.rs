use super::{repeat_line::repeat_line, ProveArgs};
use cjin_report::Report;

pub(super) fn work_left(report: &mut Report, cause: String, args: &ProveArgs) {
    report.findings.push(cause);
    report.exit = cjin_report::finish::exit_code(report, false);
    match report.exit {
        3 => crate::refusal_fault::refusal_fault(report),
        1 => {}
        _ => {
            report.exit = 5;
            if let Some(line) = repeat_line(args, report) {
                report.findings.push(line);
            }
        }
    }
}
