use cjin_runner::{BoundFaults, RunError};

pub(crate) fn package_error<'a>(faults: &'a BoundFaults, key: &'a str) -> impl Fn(String) -> RunError + Copy + 'a {
    move |message| faults.attach_run(key, RunError::from(message))
}

#[cfg(test)]
#[path = "package_error_tests.rs"]
mod tests;
