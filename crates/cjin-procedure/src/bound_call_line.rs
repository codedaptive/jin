use crate::bound_line::bound_line;
use cjin_report::{Report, StopKind};

pub(crate) fn bound_call_line(report: &mut Report, launched: usize, roots: &[String]) {
    if report.stop_kind.contains(&StopKind::Bound) {
        return;
    }
    let tests: Vec<String> = report.pending.iter().map(|(case, _)| case.id.clone()).collect();
    report.add_bound_left(roots, tests);
    if !report.bound_left_work() {
        return;
    }
    let line = bound_line(cjin_report::ENDING_STARTS[1], "", launched, false, report);
    if report.stop_line.is_none() {
        report.stop_line = Some(line);
    } else {
        report.add_finding(line);
    }
}
