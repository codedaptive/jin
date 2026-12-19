use std::path::Path;
use std::process::Command;

pub(crate) fn run(program: &str, args: &[&str], cwd: &Path, reason: &str) -> Result<String, String> {
    let mut command = Command::new(program);
    command.args(args).current_dir(cwd);
    cjin_runner::run_bounded(&mut command)?.output(&format!("{program} {}", args.join(" ")), reason)
}
