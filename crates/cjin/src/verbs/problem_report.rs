use super::ended_runs::ended_runs;
use super::finding_line::finding_line;
use super::first_fault_last::first_fault_last;
use super::first_met_last::first_met_last;
use super::told_kept::told_kept;
use super::unsaid_faults::unsaid_faults;
use crate::error_exit::error_exit;
use crate::fault_ending::fault_ending;
use cjin_cases::ToolFault;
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
    let outranking = outranking(&report);
    let late = unsaid_faults(&report, &[error, report.refusal.as_deref().unwrap_or_default()]);
    let (exit, message) = error_exit(error, allow_finding, report.faults_outrank());
    let (exit, message, earlier) = match (exit, report.refusal.take()) {
        (5, Some(fault)) => (4, error_exit(&fault, false, false).1, Some(message)),
        (exit, earlier) => (exit, message, earlier),
    };
    report.exit = if cjin_report::finish::exit_code(&report) == 1 { 1 } else { exit };
    if exit == 4 {
        let stop = stop.filter(|_| !crate::ending_given::ending_given(&report));
        let message = if report.exit == 1 && !json { message } else { first_met_last(message, &outranking) };
        if report.exit == 4 && !json {
            let (mut lines, stop) = lines_before_fault(&report, stop.as_deref(), &[earlier.as_deref().unwrap_or_default(), &message]);
            let text = first_fault_last(earlier, stop, message);
            lines.push(fault_ending(held(), &before_last(&text, &late, report.default_base.as_deref())));
            return Err(lines.join("\n"));
        }
        let stop = if report.exit == 1 {
            super::told_on_error::told_on_error(&mut report, 1, stop);
            None
        } else {
            stop
        };
        report.refusal = Some([earlier, stop, Some(message)].into_iter().flatten().collect::<Vec<_>>().join("\n"));
        if json {
            report.findings.extend(late);
        }
    } else {
        report.refusal = earlier;
        if json {
            report.findings.extend(late);
        }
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
    let shape = cjin_report::told_stop_line(0);
    let head = shape.split_once('0').map_or(shape.as_str(), |(head, _)| head);
    line.starts_with(head)
}

fn outranking(report: &Report) -> Vec<ToolFault> {
    report.faults.iter()
        .filter(|fault| !report.late_faults.iter().any(|late| late.fault.reason == fault.reason))
        .cloned()
        .collect()
}

fn before_last(text: &str, late: &[String], default_base: Option<&str>) -> String {
    let (head, last) = match text.rsplit_once('\n') {
        Some((head, last)) => (Some(head), last),
        None => (None, text),
    };
    head.into_iter().chain(late.iter().map(String::as_str)).chain(default_base).chain([last]).collect::<Vec<_>>().join("\n")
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
        match ToolFault::from_text(line) {
            Some(fault) => report.add_fault(fault),
            None => report.findings.push(line.to_owned()),
        }
    }
}
