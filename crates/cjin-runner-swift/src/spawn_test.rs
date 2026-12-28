use cjin_cases::TestCase;
use cjin_runner::{Ending, Family, Permit, RunError, StopKind};
use std::process::{Child, Stdio};
use std::time::Instant;

pub(crate) fn spawn_test(
    cmd: &procio::Cmd, cases: &[&TestCase], permit: &dyn Permit, deadline: Option<Instant>,
) -> Result<(Child, Family), RunError> {
    permit.start(cases)?;
    match cjin_runner::held_spawn(procio::command_for(cmd, None, &[], false)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())) {
        Ok(started) => {
            permit.started();
            Ok(started)
        }
        Err(e) => {
            let cut = cjin_runner::spawn_failed(cmd, e, deadline, cjin_runner::test_limit(cases.len()).0)
                .map_err(cjin_runner::StepFault::Tool)?;
            Err(RunError::from(Ending::NeverStarted {
                message: cjin_runner::stop_text(StopKind::Bound, &cases[0].id), stop: StopKind::Bound,
            }).with_fault(cut.fault))
        }
    }
}

#[cfg(test)]
#[path = "spawn_test_tests.rs"]
mod tests;
