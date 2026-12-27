use super::{bound::Bound, count_line::count_line, nothing_left::nothing_left, ProveArgs};
use cjin_report::Report;

pub(super) fn work_left(report: &mut Report, cause: String, args: &ProveArgs, bound: &Bound, stopped: usize) {
    if nothing_left(report) {
        report.exit = cjin_report::finish::exit_code(report);
        bound.told(stopped, report);
        count_line(args, report);
        return;
    }
    bound.told(stopped, report);
    report.findings.push(cause);
    report.exit = cjin_report::finish::exit_code(report);
    match report.exit {
        1 => {}
        4 if report.refusal.is_some() || report.faults_outrank() => crate::named_fault::named_fault(report),
        _ => {
            report.exit = 5;
            count_line(args, report);
        }
    }
}
