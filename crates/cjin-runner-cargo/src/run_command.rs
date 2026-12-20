use super::lock_stale::lock_stale;

use std::path::Path;
use std::process::Command;

pub(super) fn run_command(program: &str, args: &[&str], cwd: &Path, reason: &str) -> Result<String, String> {
    run_command_in(program, args, cwd, &[], reason)
}

pub(super) fn run_command_in(program: &str, args: &[&str], cwd: &Path, env: &[(String, String)], reason: &str) -> Result<String, String> {
    let mut command = Command::new(program);
    let build = args.starts_with(&["build", "--profile"]);
    if build || args.starts_with(&["test", "--doc"]) {
        command.envs(super::rebuild::build_env());
    }
    command.envs(env.iter().map(|(k, v)| (k, v)));
    command.args(args).current_dir(cwd);
    if build {
        return cjin_runner::run_build(&mut command, reason).map_err(lock_stale);
    }
    cjin_runner::run_bounded(&mut command)?.output(&format!("{program} {}", args.join(" ")), reason).map_err(lock_stale)
}
