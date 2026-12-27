use std::path::Path;

pub(crate) fn learn(
    program: &str, args: &[&str], cwd: &Path, faults: &cjin_runner::BoundFaults, key: &str,
) -> Result<String, cjin_runner::StepFault> {
    cjin_runner::run_build(&cjin_runner::cmd(program, args, cwd, &[]), "listing-timeout", faults, key)
}
