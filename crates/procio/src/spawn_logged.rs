//! `spawn_logged`: start a program with its whole output going to a log file, or stdout and stderr to two.
//!
//! No sibling unit tests: it starts the program, which a unit test may not. `spawn_error_outcome` has its own; it
//! and `logged_command` are proved by the integration tests in `tests/run_logged.rs`, `tests/run_clean_env.rs`,
//! `tests/run_clean_home.rs` and `tests/run_clean_stderr_log.rs`, which run on Windows too.

use std::ffi::OsString;
use std::path::Path;
use std::process::Child;

use crate::logged_command::logged_command;
use crate::outcome::Outcome;
use crate::spawn_error_outcome::spawn_error_outcome;
use crate::Cmd;

/// Starts the command `logged_command` builds for `cmd`: the log, the stderr log, the environment and the process
/// group or suspended start are as `logged_command` says, and its `CouldNotStart` is returned as it is. A spawn
/// error is read by `spawn_error_outcome`.
pub(crate) fn spawn_logged(
    cmd: &Cmd,
    log: &Path,
    stderr_log: Option<&Path>,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
) -> Result<Child, Outcome> {
    logged_command(cmd, log, stderr_log, kept, extra)?.spawn().map_err(|error| spawn_error_outcome(cmd, &error))
}
