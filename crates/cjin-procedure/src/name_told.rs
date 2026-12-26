use crate::later_stop::later_stop;
use crate::told_line::told_line;
use crate::wide_reason::TING;
use cjin_report::{Report, StopKind};
use cjin_runner::StopKind as RunStop;

pub(crate) fn name_told(told: Option<(RunStop, String)>, stopped: usize, no_error: bool, report: &mut Report) {
    let Some((kind, told)) = told else { return };
    if report.stop_kind.contains(&StopKind::Told) {
        return;
    }
    report.total_unknown = true;
    let raw = told.strip_prefix(TING).unwrap_or(&told);
    if !report.findings.iter().any(|line| line == raw) {
        report.findings.push(raw.to_owned());
    }
    let line = told_line(raw, stopped + usize::from(kind == RunStop::Ended));
    if !no_error || report.faults_outrank() {
        report.findings.push(line);
    } else if later_stop(report, StopKind::Told, line) {
        report.exit = cjin_report::finish::exit_code(report);
    }
    report.stop_kind.insert(StopKind::Told);
}
