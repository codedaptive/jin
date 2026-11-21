//! `spawn_logged`: start a program with its whole output going to a log file.
//!
//! No sibling unit tests: it starts the program, which a unit test may not. Its parts (`command_for`,
//! `spawn_error_outcome`) have their own; it is proved by the integration tests in `tests/run_logged.rs`.

use std::fs::File;
use std::io;
use std::path::Path;
use std::process::Child;

use crate::command_for::command_for;
use crate::outcome::Outcome;
use crate::spawn_error_outcome::spawn_error_outcome;
use crate::Cmd;

/// Creates or truncates `log` and starts `cmd` with stdout and stderr both on it. The two share one file
/// description, so their lines interleave in the order written. The processes the program starts inherit both, so
/// every one that keeps the inherited stdout and stderr writes into the log too; one that points them elsewhere
/// does not. A log that cannot be opened is `CouldNotStart` naming it; a spawn
/// error is read by `spawn_error_outcome`.
pub(crate) fn spawn_logged(cmd: &Cmd, log: &Path) -> Result<Child, Outcome> {
    let could_not_open = |error: io::Error| Outcome::CouldNotStart {
        reason: format!("could not open the log {}: {error}", log.display()),
    };
    let stdout = File::create(log).map_err(could_not_open)?;
    let stderr = stdout.try_clone().map_err(could_not_open)?;
    command_for(cmd).stdout(stdout).stderr(stderr).spawn().map_err(|error| spawn_error_outcome(cmd, &error))
}
