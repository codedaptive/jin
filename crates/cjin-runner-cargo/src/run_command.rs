use cjin_runner::BoundFaults;
use std::ffi::OsStr;
use std::path::Path;

pub(super) fn run_command_in(
    program: &OsStr, args: &[&str], cwd: &Path, env: &[(String, String)], reason: &str, faults: &BoundFaults, key: &str,
) -> Result<String, cjin_runner::StepFault> {
    let command = cjin_runner::cmd(program, args, cwd, env);
    if args.starts_with(&["build", "--profile"]) {
        return cjin_runner::run_build(&command, reason, faults, key);
    }
    let mut ended = cjin_runner::run_bounded(&command)?;
    faults.keep(key, &mut ended);
    ended.output(&cjin_runner::command_line(&command), reason)
}
