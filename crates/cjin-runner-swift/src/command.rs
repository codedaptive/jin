//! An untraced SwiftPM command (a package description, a build, a listing), ended by the invocation's one deadline.
use std::path::Path;
use std::process::Command;

/// Runs `program args` in `cwd`: its standard output, or Err with why it failed and the last lines it printed.
pub(crate) fn run(program: &str, args: &[&str], cwd: &Path) -> Result<String, String> {
    let mut command = Command::new(program);
    command.args(args).current_dir(cwd);
    cjin_runner::run_bounded(&mut command)?.output(&format!("{program} {}", args.join(" ")))
}
