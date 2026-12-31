use cjin_runner::{RunFault, StepFault};

pub(super) fn describe_fault(fault: StepFault, swift: &str, root: &str) -> StepFault {
    match fault {
        StepFault::Run(RunFault::Stopped(kind, message)) => RunFault::Stopped(kind, format!(
            "preparing {swift} package describe for {}: {message}", crate::shown(root)
        )).into(),
        failed => failed,
    }
}

#[cfg(test)]
#[path = "describe_fault_tests.rs"]
mod tests;
