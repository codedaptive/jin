use cjin_runner::{RunError, TestRun, Waited};
use std::time::{Duration, Instant};

pub(crate) fn interrupted(
    waited: Waited, by_bound: bool, id: &str, limit: Duration, limited_at: Instant,
    input_error: impl FnOnce() -> Option<RunError>, finished: impl FnOnce() -> Vec<Option<TestRun>>,
) -> Option<RunError> {
    if !matches!(waited, Waited::Bound(_)) {
        if let Some(error) = input_error() {
            return Some(error);
        }
    }
    crate::cut::cut(id, waited, by_bound, limit, limited_at, finished)
}

#[cfg(test)]
#[path = "interrupted_tests.rs"]
mod tests;
