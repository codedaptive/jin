use cjin_runner::{Ending, Family, RunError, StopKind};
use std::process::{Child, Stdio};
use std::time::Instant;

pub(crate) fn spawn_test(
    cmd: &procio::Cmd, id: &str, count: usize, deadline: Option<Instant>,
) -> Result<(Child, Family), RunError> {
    if let Some(stop) = cjin_runner::launch_refused() {
        return Err(RunError::from(Ending::NeverStarted { message: cjin_runner::stop_text(stop, id), stop }));
    }
    match cjin_runner::held_spawn(procio::command_for(cmd, None, &[], false)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())) {
        Ok(started) => Ok(started),
        Err(e) => {
            let cut = cjin_runner::spawn_failed(cmd, e, deadline, cjin_runner::test_limit(count).0)
                .map_err(cjin_runner::StepFault::Tool)?;
            Err(RunError::from(Ending::NeverStarted {
                message: cjin_runner::stop_text(StopKind::Bound, id), stop: StopKind::Bound,
            }).with_fault(cut.fault))
        }
    }
}

#[cfg(test)]
#[path = "spawn_test_tests.rs"]
mod tests;
