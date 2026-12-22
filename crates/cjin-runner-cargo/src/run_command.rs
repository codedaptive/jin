use std::ffi::OsStr;
use std::path::Path;

pub(super) fn run_command(program: &OsStr, args: &[&str], cwd: &Path, reason: &str) -> Result<String, String> {
    run_command_in(program, args, cwd, &[], reason)
}

pub(super) fn run_command_in(program: &OsStr, args: &[&str], cwd: &Path, env: &[(String, String)], reason: &str) -> Result<String, String> {
    let mut command = procio::Cmd::new(program);
    command.env.extend(env.iter().map(|(k, v)| (k.into(), v.into())));
    command.args = args.iter().map(Into::into).collect();
    command.cwd = Some(cwd.into());
    if args.starts_with(&["build", "--profile"]) {
        return cjin_runner::run_build(&command, reason);
    }
    cjin_runner::run_bounded(&command)?.output(&format!("{} {}", program.to_string_lossy(), args.join(" ")), reason)
}
