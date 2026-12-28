use cjin_report::Report;
use cjin_runner::RunFault;
use std::time::Instant;

pub(crate) fn proven_fault(report: &mut Report, error: RunFault, met: Instant, end: Option<Instant>) -> Result<(), RunFault> {
    let late = end.is_some_and(|end| met >= end)
        && matches!(&error, RunFault::Failed(text) if !text.trim_start_matches(crate::wide_reason::TING).starts_with("1:"));
    if !late && report.stop_line.is_none() {
        return Err(error);
    }
    if let RunFault::Failed(text) = error {
        if !late && !report.faults.is_empty() {
            let (fault, _) = crate::failed_fault::failed_fault(text.trim_start_matches(crate::wide_reason::TING));
            if report.faults.iter().any(|prior| prior.reason == fault.reason) { return Ok(()); }
        }
        crate::record_fault::record_fault(report, &text, late.then_some(met));
    }
    Ok(())
}

#[cfg(test)]
#[path = "proven_fault_tests.rs"]
mod tests;
