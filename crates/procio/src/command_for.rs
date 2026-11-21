//! `command_for`: the standard library's command for a `Cmd`, for a run whose output goes to a log.

use std::ffi::OsString;
use std::process::{Command, Stdio};

use crate::Cmd;

/// The program run directly (no shell) with its arguments, folder and environment. The environment is built in
/// this order, a later step winning over an earlier one: with `kept` given, the inherited environment is cleared and
/// only `kept` is set (with `None`, the whole environment is inherited); then `extra`; then `cmd.env_remove`; then
/// `cmd.env`. So a name in both `env_remove` and `env` ends with `env`'s value. Stdin is null. On unix the program
/// leads its own process group, so the tree can also be stopped as a group when a stop by pid misses one. Stdout
/// and stderr are left for the caller to point at the log.
pub(crate) fn command_for(cmd: &Cmd, kept: Option<&[(OsString, OsString)]>, extra: &[(OsString, OsString)]) -> Command {
    let mut command = Command::new(&cmd.program);
    command.args(&cmd.args).stdin(Stdio::null());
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
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command
}
