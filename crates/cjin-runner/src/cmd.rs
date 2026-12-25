use std::ffi::OsStr;
use std::path::Path;

pub fn cmd(program: impl AsRef<OsStr>, args: &[&str], cwd: &Path, env: &[(String, String)]) -> procio::Cmd {
    let mut command = procio::Cmd::new(program.as_ref());
    command.args = args.iter().map(Into::into).collect();
    command.cwd = Some(cwd.into());
    command.env.extend(env.iter().map(|(k, v)| (k.into(), v.into())));
    command
}
