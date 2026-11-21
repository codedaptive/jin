//! `spawn_error_outcome`: the outcome of a run whose program could not be spawned.

use std::io::{Error, ErrorKind};

use crate::outcome::Outcome;
use crate::Cmd;

/// A not-found error from the spawn itself is `NotInstalled`, so a PATH set in `cmd.env` is honoured. The spawn
/// reports a missing working folder as not-found too, so that case is told apart by looking for the folder. Any
/// other error is `CouldNotStart` naming the program and the error.
pub(crate) fn spawn_error_outcome(cmd: &Cmd, error: &Error) -> Outcome {
    if error.kind() != ErrorKind::NotFound {
        return Outcome::CouldNotStart {
            reason: format!("could not start {}: {error}", cmd.program.to_string_lossy()),
        };
    }
    match &cmd.cwd {
        Some(cwd) if !cwd.is_dir() => Outcome::CouldNotStart {
            reason: format!("the working folder {} does not exist", cwd.display()),
        },
        _ => Outcome::NotInstalled,
    }
}
