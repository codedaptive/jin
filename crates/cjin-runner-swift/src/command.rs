use std::path::Path;

pub(crate) fn run(program: &str, args: &[&str], cwd: &Path, reason: &str) -> Result<String, String> {
    let mut command = procio::Cmd::new(program);
    command.args = args.iter().map(Into::into).collect();
    command.cwd = Some(cwd.into());
    cjin_runner::run_bounded(&command)?.output(&format!("{program} {}", args.join(" ")), reason)
}
