use crate::{Cmd, ProcError};
use std::process::Command;

pub fn spawn_error_of(command: &Command, io: std::io::Error) -> ProcError {
    let mut cmd = Cmd::new(command.get_program());
    cmd.args = command.get_args().map(ToOwned::to_owned).collect();
    cmd.cwd = command.get_current_dir().map(ToOwned::to_owned);
    for (key, value) in command.get_envs() {
        match value {
            Some(value) => cmd.env.push((key.to_owned(), value.to_owned())),
            None => cmd.env_remove.push(key.to_owned()),
        }
    }
    crate::spawn_error::spawn_error(&cmd.program, io, crate::which_for(&cmd).is_some())
}
