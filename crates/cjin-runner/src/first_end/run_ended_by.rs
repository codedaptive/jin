use crate::{deadline, run_end_kind, stop_requested_at, StopKind};

pub fn run_ended_by(by_bound: bool) -> Option<StopKind> {
    run_end_kind(by_bound, deadline(), stop_requested_at())
}
