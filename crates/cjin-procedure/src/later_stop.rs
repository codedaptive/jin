use crate::no_progress_met::no_progress_met;
use cjin_report::{Report, StopKind};

pub(crate) fn later_stop(report: &mut Report, kind: StopKind, line: String) -> bool {
    if report.stop_kind.is_empty() && report.stop_line.is_none() && !no_progress_met(report) {
        report.stop_line = Some(line);
        report.stop_kind.insert(kind);
        return true;
    }
    if report.stop_line.as_ref() != Some(&line) && !report.findings.contains(&line) {
        report.findings.push(line);
    }
    if report.stop_line.is_some() {
        report.stop_kind.insert(kind);
    }
    false
}
