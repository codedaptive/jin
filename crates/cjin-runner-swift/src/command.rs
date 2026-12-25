use std::path::Path;

pub(crate) fn run(program: &str, args: &[&str], cwd: &Path, reason: &str) -> Result<String, String> {
    let command = crate::cmd::cmd(program, args, cwd);
    cjin_runner::run_bounded(&command)?.output(&format!("{program} {}", args.join(" ")), reason)
}
