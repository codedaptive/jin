use cjin_runner::{deadline, run_end_kind, stop_requested_at, RunError, StopKind, TestRun, Waited};
use std::time::{Duration, Instant};

pub(super) fn cut(
    id: &str, waited: Waited, by_bound: bool, limit: Duration, limited_at: Instant,
    finished: impl FnOnce() -> Vec<Option<TestRun>>,
) -> Option<RunError> {
    if matches!(waited, Waited::Quiet) {
        return Some(RunError::Partial(finished()));
    }
    let stop = cut_kind(&waited, by_bound, deadline(), limited_at, stop_requested_at())?;
    let fault = if let Waited::Bound(fault) = waited { Some(fault) } else { None };
    Some(RunError::Bounded { stop, message: cjin_execution::stop_message(id, limit, stop), kept: finished(), fault })
}

fn cut_kind(
    waited: &Waited, by_bound: bool, deadline: Option<Instant>, limited_at: Instant, told: Option<Instant>,
) -> Option<StopKind> {
    match waited {
        Waited::Bound(_) => Some(StopKind::Bound),
        Waited::Told => told.and_then(|told| run_end_kind(by_bound, deadline, Some(told))).or(Some(StopKind::Ended)),
        Waited::Limit => run_end_kind(by_bound, deadline, told.filter(|told| *told < limited_at)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "cut_tests.rs"]
mod tests;
