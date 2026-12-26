use cjin_runner::{Family, RunError, StopKind};
use std::process::{Child, Stdio};
use std::time::Instant;

pub(crate) fn spawn_test(
    cmd: &procio::Cmd, id: &str, count: usize, deadline: Option<Instant>,
) -> Result<(Child, Family), RunError> {
    if let Some(stop) = cjin_runner::launch_refused() {
        let message = cjin_execution::stop_message(id, std::time::Duration::ZERO, stop);
        return Err(RunError::Bounded { message, stop, kept: vec![None; count], fault: None });
    }
    match cjin_runner::held_spawn(procio::command_for(cmd, None, &[], false)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())) {
        Ok(started) => Ok(started),
        Err(e) => {
            let limit = cjin_runner::test_limit(count).0;
            let cut = cjin_runner::spawn_failed(cmd, e, deadline, limit)?;
            Err(RunError::Bounded {
                message: cjin_runner::stopped_at_bound(id, limit), stop: StopKind::Bound, kept: vec![None; count], fault: cut.fault,
            })
        }
    }
}

#[cfg(test)]
#[path = "spawn_test_tests.rs"]
mod tests;
