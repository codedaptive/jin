use cjin_cases::{fault_and_cause, STORE_NOT_READY, STORE_NOT_READY_NOT_KEPT};
use cjin_report::Report;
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
    report.complete_ending(Some(false));
    if let Err(RunFault::Stopped(_, text)) = result {
        report.add_finding(text);
    }
    if failed {
        report.exit = 1;
        report.findings.push(cause);
        return Ok(());
    }
    report.exit = 4;
    if report.ending_held() {
        if let Some(line) = report.stop_line.take() {
            report.hold_ending(line);
        }
    }
    Err(RunFault::Failed(first.unwrap_or(fault).error(&cause)))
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
