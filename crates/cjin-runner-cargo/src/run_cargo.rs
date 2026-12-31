use super::{build_cargo::cargo, no_wrappers::no_wrappers, run_command::run_command_in};
use cjin_runner::BoundFaults;
use std::path::Path;

pub(super) fn run_cargo(
    args: &[&str], cwd: &Path, env: &[(String, String)], reason: &str, faults: &BoundFaults, key: &str,
) -> Result<String, cjin_runner::StepFault> {
    let mut all = no_wrappers();
    all.extend_from_slice(env);
    run_command_in(&cargo(), args, cwd, &all, reason, faults, key)
}
