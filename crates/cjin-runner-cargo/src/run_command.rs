//! A build or listing command, untraced, ended by the invocation's one deadline.

use std::path::Path;
use std::process::Command;

/// Runs `program args` in `cwd` and returns its stdout, or Err with its last lines; `4:` when the invocation's bound
/// stopped it.
pub(super) fn run_command(program: &str, args: &[&str], cwd: &Path) -> Result<String, String> {
    run_command_in(program, args, cwd, &[])
}

/// `run_command` with `env` set besides (a build folder of this invocation's own, `CARGO_TARGET_DIR`).
pub(super) fn run_command_in(program: &str, args: &[&str], cwd: &Path, env: &[(String, String)]) -> Result<String, String> {
    let mut command = Command::new(program);
    if args.starts_with(&["build", "--profile"]) || args.starts_with(&["test", "--doc"]) {
        command.envs(super::rebuild::build_env());
    }
    command.envs(env.iter().map(|(k, v)| (k, v)));
    command.args(args).current_dir(cwd);
    cjin_runner::run_bounded(&mut command)?.output(&format!("{program} {}", args.join(" ")))
}
