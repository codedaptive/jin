use crate::{Cmd, ProcError};

pub fn spawn_error_of(cmd: &Cmd, io: std::io::Error) -> ProcError {
    crate::spawn_error::spawn_error(&cmd.program, io, crate::which_for(cmd).is_some())
}
