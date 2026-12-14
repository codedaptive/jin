//! A build or listing command, untraced.

use std::path::Path;
use std::process::Command;

/// Runs `program args` in `cwd` and returns its stdout, or Err with its stderr's last lines.
pub(super) fn run_command(program: &str, args: &[&str], cwd: &Path) -> Result<String, String> {
    let mut command = Command::new(program);
    if args.starts_with(&["build", "--profile"]) || args.starts_with(&["test", "--doc"]) {
        command.envs(super::rebuild::build_env());
    }
    let output = command.args(args).current_dir(cwd).output().map_err(|e| format!("{program}: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let tail: Vec<&str> = err.lines().rev().take(15).collect();
        return Err(format!("{program} {} failed:\n{}", args.join(" "), tail.into_iter().rev().collect::<Vec<_>>().join("\n")));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
