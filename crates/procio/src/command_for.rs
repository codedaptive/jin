//! `command_for`: the standard library's command for a `Cmd`, the one builder both `run` and the logged run use.

use std::ffi::OsString;
use std::process::Command;

use crate::Cmd;

/// The program run directly (no shell) with its arguments, folder and environment. The environment is built in
/// this order, a later step winning over an earlier one: with `kept` given, the inherited environment is cleared and
/// only `kept` is set (with `None`, the whole environment is inherited); then `extra`; then `cmd.env_remove`; then
/// `cmd.env`. So a name in both `env_remove` and `env` ends with `env`'s value. On unix, with `own_group` set, the
/// program leads a new process group of its own (group id = its pid), so it can be stopped with every process in
/// that group; without it the program stays in the caller's group, so a Ctrl-C at the caller's terminal still
/// reaches it. No standard stream is set: the caller points stdin, stdout and stderr where it needs them.
pub(crate) fn command_for(
    cmd: &Cmd,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
    #[cfg_attr(not(unix), allow(unused_variables))] own_group: bool,
) -> Command {
    let mut command = Command::new(&cmd.program);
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
    if own_group {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command
}
