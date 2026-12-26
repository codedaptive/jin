use crate::bound_line::bound_line;
use cjin_report::{Report, StopKind};

pub(crate) fn bound_call_line(report: &mut Report, launched: usize, roots: &[String]) {
    if report.stop_kind.contains(&StopKind::Bound) || (report.pending.is_empty() && roots.is_empty()) {
        return;
    }
    let line = bound_line("", roots, launched, false, report).trim_end().to_owned();
    if report.stop_line.is_none() {
        report.stop_line = Some(line);
    } else {
        report.add_finding(line);
    }
}
