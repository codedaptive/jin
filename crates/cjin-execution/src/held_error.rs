use cjin_runner::{MetFault, RunError, StopKind};
use std::time::Duration;

pub(super) fn held_error(
    id: &str, limit: Duration, cases: usize, held: RunError, cut: Option<StopKind>,
    fault: Option<MetFault>, mark: Option<MetFault>,
) -> RunError {
    cut.filter(|kind| mark.is_none() && *kind != StopKind::Bound)
        .map_or(held, |kind| super::stop_error::stop_error(id, limit, kind, cases, false, None))
        .with_fault(fault)
        .with_fault(mark)
}
