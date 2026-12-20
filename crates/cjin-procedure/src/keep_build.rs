use crate::cause_line::cause_line;
use crate::record_fault::record_fault;
use crate::stopped::stopped;
use crate::wide_reason::TING;
use crate::Proved;
use cjin_report::Report;

pub(crate) fn keep_build(
    error: Option<String>, result: &mut Result<Proved, String>, report: &mut Report, restart_findings: usize,
) {
    let Some(error) = error else { return };
    let build = error.trim_start_matches(TING);
    if !build.starts_with("1:") {
        return;
    }
    match result {
        Err(restart) if stopped(restart) => {
            note_stop(&mut report.not_run, restart);
            move_stops(report, restart_findings);
        }
        Err(restart) => record_fault(report, restart),
        Ok(_) if !move_stops(report, restart_findings) => return,
        Ok(_) => {}
    }
    *result = Err(build.to_owned());
}

fn move_stops(report: &mut Report, restart_findings: usize) -> bool {
    let before = report.findings.len();
    for finding in report.findings.extract_if(..restart_findings, |line| stopped(line)) {
        note_stop(&mut report.not_run, &finding);
    }
    report.findings.len() != before
}

fn note_stop(not_run: &mut Vec<String>, text: &str) {
    let line = cause_line(text);
    if !not_run.iter().any(|entry| entry == line) {
        not_run.push(line.to_owned());
    }
}
