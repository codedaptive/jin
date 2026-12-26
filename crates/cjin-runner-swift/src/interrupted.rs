use cjin_runner::{stopped_at_bound, told_to_stop, RunError, TestRun, Waited};
use std::time::Duration;

pub(crate) fn interrupted(
    waited: Waited, by_bound: bool, id: &str, limit: Duration,
    input_error: impl FnOnce() -> Option<RunError>, finished: impl FnOnce() -> Vec<Option<TestRun>>,
) -> Option<RunError> {
    if !matches!(waited, Waited::Bound(_)) {
        if let Some(error) = input_error() {
            return Some(error);
        }
    }
    let (message, fault) = match waited {
        Waited::Quiet => return Some(RunError::Partial(finished())),
        Waited::Told => (told_to_stop(id), None),
        Waited::Bound(fault) => (stopped_at_bound(id, limit), Some(fault)),
        Waited::Limit if by_bound => (stopped_at_bound(id, limit), None),
        Waited::Limit | Waited::Exited(_) => return None,
    };
    Some(RunError::Bounded { message, kept: finished(), fault })
}

#[cfg(test)]
#[path = "interrupted_tests.rs"]
mod tests;
