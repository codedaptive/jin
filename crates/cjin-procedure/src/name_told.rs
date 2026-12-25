use crate::later_stop::later_stop;
use crate::told_line::told_line;
use crate::wide_reason::TING;
use cjin_report::{Report, StopKind, ENDING_STARTS};

pub(crate) fn name_told(told: Option<String>, ended: usize, no_error: bool, report: &mut Report) {
    let Some(told) = told else { return };
    let [own, _] = ENDING_STARTS;
    if report.stop_kind == Some(StopKind::Told) || report.findings.iter().any(|line| line.starts_with(own)) {
        return;
    }
    report.total_unknown = true;
    let raw = told.strip_prefix(TING).unwrap_or(&told);
    if !report.findings.iter().any(|line| line == raw) {
        report.findings.push(raw.to_owned());
    }
    let line = told_line(raw, ended);
    if !no_error || !report.faults.is_empty() {
        report.findings.push(line);
    } else if later_stop(report, StopKind::Told, line) {
        report.exit = cjin_report::finish::exit_code(report);
    }
}
