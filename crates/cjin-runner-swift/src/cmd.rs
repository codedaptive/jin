use std::path::Path;

pub(crate) fn cmd(program: &str, args: &[&str], cwd: &Path) -> procio::Cmd {
    let mut command = procio::Cmd::new(program);
    command.args = args.iter().map(Into::into).collect();
    command.cwd = Some(cwd.into());
    command
}
