use cjin_report::{Report, StopKind};

pub(crate) fn told_finding(report: &mut Report, line: Option<String>) -> bool {
    if crate::ending_given::ending_given(report) {
        return false;
    }
    if let Some(line) = line {
        report.hold_ending(line);
    }
    if report.stop_kind.is_empty() {
        report.stop_kind.insert(StopKind::Told);
    }
    true
}
