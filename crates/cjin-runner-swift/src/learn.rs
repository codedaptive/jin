use std::path::Path;

pub(crate) fn learn(program: &str, args: &[&str], cwd: &Path) -> Result<String, String> {
    let mut command = procio::Cmd::new(program);
    command.args = args.iter().map(Into::into).collect();
    command.cwd = Some(cwd.into());
    cjin_runner::run_build(&command, "listing-timeout")
}
