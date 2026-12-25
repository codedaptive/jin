use cjin_report::{Report, StopKind};

pub(crate) fn told_finding(report: &mut Report, line: Option<String>) -> bool {
    if crate::ending_given::ending_given(report) {
        return false;
    }
    report.findings.extend(line);
    if report.stop_kind.is_none() {
        report.stop_kind = Some(StopKind::Told);
    }
    true
}
