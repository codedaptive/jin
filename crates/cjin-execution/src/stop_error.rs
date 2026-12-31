use cjin_runner::{Ending, MetFault, RunError, StopKind};
use std::time::Duration;

pub(super) fn stop_error(
    id: &str, limit: Duration, stop: StopKind, cases: usize, refused: bool, late: Option<MetFault>,
) -> RunError {
    if late.is_some() || refused {
        return RunError::from(Ending::NeverStarted { message: cjin_runner::stop_text(stop, id), stop }).with_fault(late);
    }
    RunError::from(Ending::Bounded { message: super::stop_message(id, limit, stop), stop })
        .with_kept(vec![None; cases.max(1)])
}
