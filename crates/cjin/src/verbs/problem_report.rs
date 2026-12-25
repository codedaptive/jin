use super::ended_runs::ended_runs;
use super::finding_line::finding_line;
use super::first_fault_last::first_fault_last;
use super::first_met_last::first_met_last;
use super::told_kept::told_kept;
use crate::error_exit::error_exit;
use crate::fault_ending::fault_ending;
use cjin_report::{Report, ENDING_STARTS};

pub(crate) fn problem_report(
    mut report: Report,
    error: &str,
    json: bool,
    allow_finding: bool,
    told: &dyn Fn(usize) -> Option<String>,
    held: &dyn Fn() -> Option<String>,
) -> Result<Report, String> {
    let ended = ended_runs(&report.ran, error);
    let stop = told_kept(told(ended), ended, crate::ending_kept::ending_kept(&report, crate::save_failed::save_failed(error)));
    let (exit, message) = error_exit(error, allow_finding, &report.faults);
    let (exit, message, earlier) = match (exit, report.refusal.take()) {
        (5, Some(fault)) => (4, error_exit(&fault, false, &[]).1, Some(message)),
        (exit, earlier) => (exit, message, earlier),
    };
    report.exit = if cjin_report::finish::exit_code(&report) == 1 { 1 } else { exit };
    if exit == 4 {
        let stop = stop.filter(|_| !crate::ending_given::ending_given(&report));
        let message = if report.exit == 1 && !json { message } else { first_met_last(message, &report.faults) };
        if report.exit == 4 && !json {
            let (mut lines, stop) = lines_before_fault(&report, stop.as_deref(), &[earlier.as_deref().unwrap_or_default(), &message]);
            let text = first_fault_last(earlier, stop, message);
            let text = match (report.default_base.as_deref(), text.rsplit_once('\n')) {
                (Some(line), Some((head, last))) => format!("{head}\n{line}\n{last}"),
                (Some(line), None) => format!("{line}\n{text}"),
                (None, _) => text,
            };
            lines.push(fault_ending(held(), &text));
            return Err(lines.join("\n"));
        }
        let stop = if report.exit == 1 {
            super::told_on_error::told_on_error(&mut report, 1, stop);
            None
        } else {
            stop
        };
        report.refusal = Some([earlier, stop, Some(message)].into_iter().flatten().collect::<Vec<_>>().join("\n"));
    } else {
        report.refusal = earlier;
        let call_exit = report.exit;
        if call_exit != 1 {
            report.findings.push(message);
            super::told_on_error::told_on_error(&mut report, call_exit, stop);
        } else {
            super::told_on_error::told_on_error(&mut report, call_exit, stop);
            if exit == 1 {
                stop_findings(&mut report, message);
            } else {
                report.findings.push(message);
            }
        }
    }
    crate::named_fault::named_fault(&mut report);
    Ok(report)
}

fn cli_told(line: &str) -> bool {
    line.strip_prefix(ENDING_STARTS[0]).is_some_and(|rest| rest.starts_with(crate::stop_line::TOLD_BODY))
}

fn lines_before_fault<'a>(report: &'a Report, stop: Option<&'a str>, said: &[&'a str]) -> (Vec<String>, Option<String>) {
    let mut said: Vec<&str> = said.iter().flat_map(|text| text.lines()).collect();
    let core_told = report.stop_line.iter().chain(&report.findings).map(String::as_str)
        .chain(said.iter().copied())
        .any(|line| line.starts_with(ENDING_STARTS[0]) && !cli_told(line));
    let mut unsaid = |line: &&'a str| {
        let told_twice = core_told && cli_told(line);
        let new = !told_twice && !said.contains(line);
        if new {
            said.push(line);
        }
        new
    };
    let findings = report.findings.iter().map(String::as_str).filter(&mut unsaid)
        .map(|line| if ENDING_STARTS.iter().any(|start| line.starts_with(start)) { line.to_owned() } else { finding_line(line) })
        .collect();
    let told: Vec<&str> = stop.into_iter().chain(report.stop_line.as_deref()).filter(unsaid).collect();
    (findings, (!told.is_empty()).then(|| told.join("\n")))
}

fn stop_findings(report: &mut Report, message: String) {
    if !message.contains("tool fault: ") {
        report.findings.push(message);
        return;
    }
    for line in message.lines() {
        match cjin_cases::ToolFault::from_text(line) {
            Some(fault) => report.add_fault(fault),
            None => report.findings.push(line.to_owned()),
        }
    }
}
