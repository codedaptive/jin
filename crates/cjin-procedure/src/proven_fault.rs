use cjin_report::Report;
use std::time::Instant;

pub(crate) fn proven_fault(report: &mut Report, error: String, met: Instant, end: Option<Instant>) -> Result<(), String> {
    let stopped = crate::stop_of::stop_of(&error).is_some() || error.trim_start_matches(crate::wide_reason::TING).starts_with("1:");
    let late = !stopped && end.is_some_and(|end| met >= end);
    if !late && report.stop_line.is_none() {
        return Err(error);
    }
    if !stopped {
        crate::record_fault::record_fault(report, &error, late.then_some(met));
    }
    Ok(())
}

#[cfg(test)]
#[path = "proven_fault_tests.rs"]
mod tests;
