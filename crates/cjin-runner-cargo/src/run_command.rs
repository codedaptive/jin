use std::path::Path;

pub(super) fn run_command(program: &str, args: &[&str], cwd: &Path, reason: &str) -> Result<String, String> {
    run_command_in(program, args, cwd, &[], reason)
}

pub(super) fn run_command_in(program: &str, args: &[&str], cwd: &Path, env: &[(String, String)], reason: &str) -> Result<String, String> {
    let mut command = procio::Cmd::new(program);
    let build = args.starts_with(&["build", "--profile"]);
    if build || args.starts_with(&["test", "--doc"]) {
        command.env = super::rebuild::build_env(reason)?.into_iter().map(|(k, v)| (k.into(), v.into())).collect();
    }
    command.env.extend(env.iter().map(|(k, v)| (k.into(), v.into())));
    command.args = args.iter().map(Into::into).collect();
    command.cwd = Some(cwd.into());
    if build {
        return cjin_runner::run_build(&command, reason);
    }
    cjin_runner::run_bounded(&command)?.output(&format!("{program} {}", args.join(" ")), reason)
}
