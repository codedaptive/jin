use super::{repeat_line::repeat_line, ProveArgs};
use cjin_report::Report;

pub(super) fn work_left(report: &mut Report, cause: String, args: &ProveArgs) {
    report.findings.push(cause);
    let refusal = report.refusal.take();
    let exit = cjin_report::finish::exit_code(report, false);
    report.refusal = refusal;
    match exit {
        1 => report.exit = 1,
        _ if report.refusal.is_some() => {
            report.exit = 4;
            crate::refusal_fault::refusal_fault(report);
        }
        _ if report.exit == 4 => {}
        _ => {
            report.exit = 5;
            report.findings.push(repeat_line(args, report));
        }
    }
}
