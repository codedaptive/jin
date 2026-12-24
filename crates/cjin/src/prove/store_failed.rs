use cjin_procedure::Proved;
use cjin_report::Report;

pub(super) fn store_failed(error: &str, report: &Report, listings_saved: usize) -> Option<(Proved, String)> {
    if !crate::save_failed::save_failed(error)
        && !cjin_cases::ToolFault::from_text(error).is_some_and(|fault| fault.reason == cjin_cases::STORE_NOT_READY)
    {
        return None;
    }
    let stopped = report.ran.iter().filter(|run| {
        cjin_runner::ended_by_stop(&run.output) || cjin_runner::at_bound(&run.output)
    }).count();
    Some((Proved { launched: report.ran.len(), stopped, listings_saved, ..Default::default() }, cjin_cases::ToolFault::cause(error)?))
}

#[cfg(test)]
#[path = "store_failed_tests.rs"]
mod tests;
