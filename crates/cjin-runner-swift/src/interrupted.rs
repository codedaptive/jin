use cjin_runner::{note_run_end, RunError, TestRun, Waited};
use std::time::{Duration, Instant};

#[allow(clippy::too_many_arguments)]
pub(crate) fn interrupted(
    waited: Waited, by_bound: bool, id: &str, limit: Duration, limited_at: Instant,
    told: Option<Instant>, input_error: impl FnOnce() -> Option<RunError>,
    finished: impl FnOnce() -> Vec<Option<TestRun>>,
) -> Option<RunError> {
    if matches!(waited, Waited::Exited(_)) && told.is_some() {
        return crate::cut::cut(id, waited, by_bound, limit, limited_at, told, note_run_end, finished).or_else(input_error);
    }
    if !matches!(waited, Waited::Bound(_)) {
        if let Some(error) = input_error() {
            return Some(error);
        }
    }
    crate::cut::cut(id, waited, by_bound, limit, limited_at, told, note_run_end, finished)
}

#[cfg(test)]
#[path = "interrupted_tests.rs"]
mod tests;
