use cjin_runner::{deadline, run_end_kind, RunError, StopKind, TestRun, Waited};
use std::time::{Duration, Instant};

#[allow(clippy::too_many_arguments)]
pub(super) fn cut(
    id: &str, waited: Waited, by_bound: bool, limit: Duration, limited_at: Instant,
    told: Option<Instant>, note_end: impl FnOnce(), finished: impl FnOnce() -> Vec<Option<TestRun>>,
) -> Option<RunError> {
    if matches!(waited, Waited::Quiet) {
        return Some(RunError::Partial(finished()));
    }
    let exited = matches!(waited, Waited::Exited(_));
    if exited && told.is_none() {
        return None;
    }
    let kept = finished();
    let cut_short = exited && kept.iter().any(Option::is_none);
    let stop = cut_kind(&waited, cut_short, by_bound, deadline(), limited_at, told)?;
    if cut_short {
        note_end();
    }
    let fault = if let Waited::Bound(fault) = waited { Some(fault) } else { None };
    Some(RunError::Bounded { stop, message: cjin_execution::stop_message(id, limit, stop), kept, fault })
}

fn cut_kind(
    waited: &Waited, cut_short: bool, by_bound: bool, deadline: Option<Instant>, limited_at: Instant, told: Option<Instant>,
) -> Option<StopKind> {
    match waited {
        Waited::Exited(_) if cut_short => {
            told.map(|told| run_end_kind(by_bound, deadline, Some(told)).unwrap_or(StopKind::Ended))
        }
        Waited::Bound(_) => Some(StopKind::Bound),
        Waited::Told => told.and_then(|told| run_end_kind(by_bound, deadline, Some(told))).or(Some(StopKind::Ended)),
        Waited::Limit => run_end_kind(by_bound, deadline, told.filter(|told| *told < limited_at)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "cut_tests.rs"]
mod tests;
