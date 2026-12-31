use cjin_runner::{BoundFaults, RunError, StepFault};

pub(crate) fn package_error<'a>(faults: &'a BoundFaults, key: &'a str) -> impl Fn(StepFault) -> RunError + Copy + 'a {
    move |fault| faults.attach_run(key, RunError::from(fault))
}

#[cfg(test)]
#[path = "package_error_tests.rs"]
mod tests;
