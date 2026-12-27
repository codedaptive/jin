use cjin_cases::{ToolFault, STORE_NOT_READY};
use cjin_procedure::Proved;
use cjin_runner::RunFault;

pub(super) fn store_failed(
    error: &RunFault, launched: usize, stopped: usize, listings_saved: usize,
) -> Option<(Proved, String)> {
    let text = match error {
        RunFault::Failed(text) => text,
        RunFault::Stopped(_, text) if crate::save_failed::save_failed(text) => text,
        RunFault::Stopped(..) => return None,
    };
    let split = cjin_cases::fault_and_cause(text);
    if !crate::save_failed::save_failed(text)
        && split.as_ref().is_none_or(|(fault, _)| fault.reason != STORE_NOT_READY)
    {
        return None;
    }
    let cause = split.map_or_else(|| ToolFault::cause(text), |(_, cause)| cause)?;
    Some((Proved { launched, stopped, listings_saved, ..Default::default() }, cause))
}

#[cfg(test)]
#[path = "store_failed_tests.rs"]
mod tests;
