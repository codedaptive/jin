use cjin_cases::{ToolFault, STORE_NOT_READY};
use cjin_procedure::Proved;
use cjin_runner::RunFault;

pub(super) fn store_failed(
    error: &RunFault, launched: usize, stopped: usize, listings_saved: usize,
) -> Option<(Proved, String)> {
    let RunFault::Failed(text) = error else { return None };
    if !crate::save_failed::save_failed(text)
        && !ToolFault::from_text(text).is_some_and(|fault| fault.reason == STORE_NOT_READY)
    {
        return None;
    }
    Some((Proved { launched, stopped, listings_saved, ..Default::default() }, ToolFault::cause(text)?))
}

#[cfg(test)]
#[path = "store_failed_tests.rs"]
mod tests;
