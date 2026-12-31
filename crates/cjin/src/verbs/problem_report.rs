use crate::finding_line::finding_line;
use super::{first_fault_last::first_fault_last, first_met_last::first_met_last, unsaid_faults::unsaid_faults};
use crate::error_exit::error_exit;
use crate::fault_ending::fault_ending;
use crate::read_only_refused::read_only_refused;
use cjin_cases::ToolFault;
use cjin_report::{Report, ENDING_STARTS};
use cjin_runner::RunFault;

pub(crate) fn problem_report(
    mut report: Report,
    error: &RunFault,
    json: bool,
    allow_finding: bool,
    ended: usize,
    told: &dyn Fn(usize) -> Option<String>,
    held: &dyn Fn() -> Option<String>,
    log: &dyn Fn(&str) -> Option<String>,
    ending: &dyn Fn(&mut Report),
) -> Result<Report, String> {
    let kept = crate::ending_kept::ending_kept(&report, report.receipt_written == Some(false), read_only_refused(error.message()));
    let stop = told(ended);
    let worded = |line| super::worded_stop::worded_stop(line, kept);
    let outranking = outranking(&report);
    let late = unsaid_faults(&report, &[error.message(), &report.shown_refusal().unwrap_or_default()]);
    let (exit, message) = error_exit(error, allow_finding, report.faults_outrank(), report.receipt_written);
    let (exit, message, earlier) = match (exit, report.refusal.take()) {
        (5, Some(fault)) => (4, error_exit(&RunFault::Failed(fault), false, false, report.receipt_written).1, Some(message).filter(|s| !s.is_empty())),
        (exit, earlier) => (exit, message, earlier),
    };
    report.exit = if cjin_report::finish::exit_code(&report) == 1 { 1 } else { exit };
    if exit == 4 {
        let message = if json { named_findings(&mut report, &message).to_owned() } else { message };
        let mut stop = stop.filter(|_| !crate::ending_given::ending_given(&report));
        let message = if report.exit == 1 && !json { message } else { first_met_last(message, &outranking) };
        if report.exit == 4 && !json {
            let earlier = joined([report.shown_refusal(), earlier]);
            let stop = stop.map(worded);
            let (lines, stop) = lines_before_fault(&report, stop.as_deref(), &[earlier.as_deref().unwrap_or_default(), &message]);
            let text = first_fault_last(earlier, stop, message);
            let ending = fault_ending(held(), &before_last(&text, &late, report.default_base.as_deref()));
            let said = lines.iter().chain([&ending]).map(String::as_str).collect::<Vec<_>>().join("\n");
            (report.findings, report.held_endings) = (lines, Vec::new());
            log(&said).into_iter().for_each(|line| crate::tool_fault_log::before_ending(&mut report, line));
            return Err([report.findings, vec![ending]].concat().join("\n"));
        }
        if report.exit == 1 {
            super::told_on_error::told_on_error(&mut report, 1, stop.take().map(worded));
        }
        if let Some(line) = stop {
            report.refusal_endings.push((earlier, line));
            report.refusal = Some(message);
            report.complete_ending(kept);
        } else {
            report.refusal = joined([earlier, Some(message)]);
        }
        if json {
            report.findings.extend(late);
        }
    } else {
        report.refusal = earlier;
        if json {
            report.findings.extend(late);
        }
        record_ending(&mut report, exit, message, stop.map(worded));
    }
    crate::named_fault::named_fault(&mut report);
    ending(&mut report);
    crate::told_repeat::told_repeat(&mut report);
    Ok(report)
}

fn joined(parts: [Option<String>; 2]) -> Option<String> {
    parts.into_iter().flatten().reduce(|all, part| all + "\n" + &part)
}

fn record_ending(report: &mut Report, exit: i32, message: String, mut stop: Option<String>) {
    let failed = report.exit == 1;
    if failed {
        super::told_on_error::told_on_error(report, 1, stop.take());
    }
    if exit == 1 {
        if !message.is_empty() {
            stop_findings(report, message);
        }
        return;
    }
    let rest = named_findings(report, &message);
    if !failed && cjin_report::is_told_line(rest) {
        stop = Some(rest.to_owned());
    } else if !rest.is_empty() {
        report.findings.push(rest.to_owned());
    }
    if !failed {
        super::told_on_error::told_on_error(report, exit, stop);
    }
}

fn named_findings<'a>(report: &mut Report, mut rest: &'a str) -> &'a str {
    while let Some((line, after)) = rest.strip_prefix("finding: ").and_then(|text| text.split_once('\n')) {
        report.findings.push(line.to_owned());
        rest = after;
    }
    rest
}

fn outranking(report: &Report) -> Vec<ToolFault> {
    report.faults.iter().filter(|fault| !report.is_late(&fault.reason)).cloned().collect()
}

fn before_last(text: &str, late: &[String], default_base: Option<&str>) -> String {
    let (head, last) = text.rsplit_once('\n').map_or((None, text), |(head, last)| (Some(head), last));
    head.into_iter().chain(late.iter().map(String::as_str)).chain(default_base).chain([last]).collect::<Vec<_>>().join("\n")
}

fn lines_before_fault<'a>(report: &'a Report, stop: Option<&'a str>, said: &[&'a str]) -> (Vec<String>, Option<String>) {
    let mut said: Vec<&str> = said.iter().flat_map(|text| text.lines()).collect();
    let core_told = report.stop_line.iter().chain(report.shown_findings()).map(String::as_str)
        .chain(said.iter().copied())
        .any(|line| line.starts_with(ENDING_STARTS[0]) && !cjin_report::is_told_line(line));
    let told_twice = |line: &str| core_told && cjin_report::is_told_line(line);
    let shown: Vec<&str> = report.shown_findings().map(String::as_str)
        .filter(|line| !told_twice(line) && !said.contains(line)).collect();
    let ends_call = |line: &str| ENDING_STARTS.iter().any(|start| line.starts_with(start));
    let mut findings: Vec<String> = shown.iter()
        .map(|&line| if ends_call(line) { line.to_owned() } else { finding_line(line) })
        .collect();
    said.extend(shown);
    let unsaid = |line: &&'a str| {
        let new = !told_twice(line) && !said.contains(line);
        said.push(line);
        new
    };
    let at = findings.iter().position(|line| ends_call(line)).unwrap_or(findings.len());
    findings.splice(at..at, report.feedback.iter().map(|feedback| feedback.text()));
    let told: Vec<&str> = stop.into_iter().chain(report.stop_line.as_deref()).filter(unsaid).collect();
    (findings, (!told.is_empty()).then(|| told.join("\n")))
}

fn stop_findings(report: &mut Report, message: String) {
    if !message.contains("tool fault: ") {
        return cjin_procedure::result_stop(report, &message);
    }
    for line in message.lines() {
        match ToolFault::from_text(line) {
            Some(fault) => report.add_fault(fault),
            None => report.findings.push(line.to_owned()),
        }
    }
}
