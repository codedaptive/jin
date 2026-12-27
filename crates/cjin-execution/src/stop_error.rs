use cjin_runner::{MetFault, RunError, StopKind};

pub(super) fn stop_error(message: String, stop: StopKind, cases: usize, refused: bool, late: Option<MetFault>) -> RunError {
    if late.is_some() || refused {
        return RunError::NeverStarted { message, stop, fault: late };
    }
    RunError::Bounded { message, stop, kept: vec![None; cases.max(1)], fault: None }
}
