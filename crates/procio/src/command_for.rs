//! `command_for`: the standard library's command for a `Cmd`, for a run whose output goes to a log.

use std::process::{Command, Stdio};

use crate::Cmd;

/// The program run directly (no shell) with its arguments, folder and environment; `env_remove` is applied before
/// `env`, so a name in both ends with `env`'s value. Stdin is null. On unix the program leads its own process
/// group, so the tree can also be stopped as a group when a stop by pid misses one. Stdout and stderr are left for
/// the caller to point at the log.
pub(crate) fn command_for(cmd: &Cmd) -> Command {
    let mut command = Command::new(&cmd.program);
    command.args(&cmd.args).stdin(Stdio::null());
    if let Some(cwd) = &cmd.cwd {
        command.current_dir(cwd);
    }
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
