use std::ffi::OsStr;
use std::path::Path;

pub(super) fn run_command_in(program: &OsStr, args: &[&str], cwd: &Path, env: &[(String, String)], reason: &str) -> Result<String, String> {
    let command = cjin_runner::cmd(program, args, cwd, env);
    if args.starts_with(&["build", "--profile"]) {
        return cjin_runner::run_build(&command, reason);
    }
    cjin_runner::run_bounded(&command)?.output(&format!("{} {}", program.to_string_lossy(), args.join(" ")), reason)
}
