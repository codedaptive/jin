use cjin_runner::{MetFault, RunError, StopKind};
use std::time::Duration;

pub(super) fn stop_error(
    id: &str, limit: Duration, stop: StopKind, cases: usize, refused: bool, late: Option<MetFault>,
) -> RunError {
    if late.is_some() || refused {
        return RunError::NeverStarted { message: cjin_runner::stop_text(stop, id), stop, fault: late };
    }
    RunError::Bounded { message: super::stop_message(id, limit, stop), stop, kept: vec![None; cases.max(1)], fault: None }
}
