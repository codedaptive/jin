//! A build or listing command, untraced, ended by the invocation's one deadline.

use std::path::Path;
use std::process::Command;

pub(super) fn run_command(program: &str, args: &[&str], cwd: &Path) -> Result<String, String> {
    run_command_in(program, args, cwd, &[])
}

pub(super) fn run_command_in(program: &str, args: &[&str], cwd: &Path, env: &[(String, String)]) -> Result<String, String> {
    let mut command = Command::new(program);
    let build = args.starts_with(&["build", "--profile"]);
    if build || args.starts_with(&["test", "--doc"]) {
        command.envs(super::rebuild::build_env());
    }
    command.envs(env.iter().map(|(k, v)| (k, v)));
    command.args(args).current_dir(cwd);
    let what = format!("{program} {}", args.join(" "));
    if !build {
        return cjin_runner::run_bounded(&mut command)?.output(&what);
    }
    cjin_runner::run_bounded(&mut command).map_err(|e| format!("4:{e}"))?.build_output(&what)
}
