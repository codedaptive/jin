use std::ffi::OsString;
#[cfg(windows)]
use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
use crate::{is_executable::is_executable, resolve_program::resolve_program};
use crate::Cmd;

pub fn command_for(
    cmd: &Cmd,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
    #[cfg_attr(not(any(unix, windows)), allow(unused_variables))] own_tree: bool,
) -> Command {
    #[cfg(windows)]
    let program = resolve_program(cmd, kept, extra, |name| std::env::var_os(name), is_executable)
        .map_or_else(|| cmd.program.clone(), PathBuf::into_os_string);
    #[cfg(not(windows))]
    let program = &cmd.program;
    let mut command = Command::new(program);
    command.args(&cmd.args);
    if let Some(cwd) = &cmd.cwd {
        command.current_dir(cwd);
    }
    if let Some(kept) = kept {
        command.env_clear().envs(kept.iter().map(|(name, value)| (name, value)));
    }
    command.envs(extra.iter().map(|(name, value)| (name, value)));
    for name in &cmd.env_remove {
        command.env_remove(name);
    }
    for (name, value) in &cmd.env {
        command.env(name, value);
    }
    #[cfg(unix)]
    if own_tree {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    if own_tree {
        use std::os::windows::process::CommandExt;
        command.creation_flags(windows_sys::Win32::System::Threading::CREATE_SUSPENDED);
    }
    crate::seal_fds(&mut command, kept.is_none());
    command
}
