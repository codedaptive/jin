use cjin_cases::{fault_and_cause, STORE_NOT_READY, STORE_NOT_READY_NOT_KEPT};
use cjin_report::{kept_line, kept_lines, Report};
use cjin_runner::RunFault;

pub(crate) fn unkept_ending(report: &mut Report, result: Result<(), RunFault>, reason: &str) -> Result<(), RunFault> {
    let found = crate::found_failure::found_failure(&result);
    let failed = crate::exit_one::exit_one(report) || found.is_some();
    if let Some(stop) = found {
        crate::result_stop::result_stop(report, stop);
    } else if let Err(RunFault::Failed(text)) = &result {
        carry_error(report, text, failed);
    }
    let first = report.faults.iter().find(|fault| !report.is_late(&fault.reason))
        .filter(|fault| fault.reason != STORE_NOT_READY).cloned();
    let fault = cjin_cases::ToolFault::store_not_ready();
    report.add_fault(fault.clone());
    let cause = format!("{STORE_NOT_READY_NOT_KEPT}{reason}");
    report.receipt_written = Some(false);
    crate::stop_kept::stop_kept(report, false);
    unkept_endings(report);
    if let Err(RunFault::Stopped(_, text)) = result {
        report.add_finding(text);
    }
    if failed {
        report.exit = 1;
        report.findings.push(cause);
        unkept_stop_line(report);
        Ok(())
    } else {
        report.exit = 4;
        unkept_call_line(report);
        Err(RunFault::Failed(first.unwrap_or(fault).error(&cause)))
    }
}

fn unkept_endings(report: &mut Report) {
    for text in report.findings.iter_mut().chain(report.refusal.as_mut()) {
        *text = kept_lines(text, false);
    }
}

fn carry_error(report: &mut Report, error: &str, failed: bool) {
    match fault_and_cause(error) {
        Some((fault, cause)) if failed || fault.reason != STORE_NOT_READY => {
            report.add_fault(fault);
            report.findings.extend(cause);
        }
        Some(_) => {}
        None => report.findings.push(error.to_owned()),
    }
}

fn unkept_stop_line(report: &mut Report) {
    if report.ending_held() {
        report.stop_line = report.stop_line.as_deref().map(|line| kept_line(line, false));
    }
}

fn unkept_call_line(report: &mut Report) {
    if !report.ending_held() {
        return;
    }
    let Some(line) = report.stop_line.take().map(|line| kept_line(&line, false)) else { return };
    if !report.findings.contains(&line) {
        report.findings.push(line);
    }
}
