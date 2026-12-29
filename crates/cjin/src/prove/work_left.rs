use super::{bound::Bound, nothing_left::nothing_left};
use cjin_report::Report;

pub(super) fn work_left(report: &mut Report, cause: String, bound: &Bound, stopped: usize) {
    if nothing_left(report) {
        report.exit = cjin_report::finish::exit_code(report);
        bound.told(stopped, report);
        return;
    }
    bound.told(stopped, report);
    report.findings.push(cause);
    report.exit = cjin_report::finish::exit_code(report);
    match report.exit {
        1 => {}
        4 if report.shown_refusal().is_some() || report.faults_outrank() => crate::named_fault::named_fault(report),
        _ => report.exit = 5,
    }
}
