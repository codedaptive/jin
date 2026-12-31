use cjin_report::{Report, StopKind};

pub(crate) fn not_proven(report: &mut Report, id: &str, word: &str, why: &str, next: &str) {
    let line = format!("not proven: {id} {word}{why}. {next}");
    if let Some(line) = report.real_stop(StopKind::NotProven, line) {
        report.findings.push(line);
    }
}
