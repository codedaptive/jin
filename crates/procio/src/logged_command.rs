//! `logged_command`: build the command for a logged run, its output going to a log file, or stdout and stderr to
//! two.
//!
//! No sibling unit tests: it creates and truncates real files, which a unit test may not. Its part `command_for`
//! has its own; it is proved by the integration tests in `tests/run_logged.rs`, `tests/run_clean_env.rs`,
//! `tests/run_clean_home.rs` and `tests/run_clean_stderr_log.rs`, which run on Windows too.

use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::command_for::command_for;
use crate::outcome::Outcome;
use crate::Cmd;

pub(crate) fn logged_command(
    cmd: &Cmd,
    log: &Path,
    stderr_log: Option<&Path>,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
) -> Result<Command, Outcome> {
    if stderr_log == Some(log) {
        let reason = format!("the stderr log is the log itself: {}", log.display());
        return Err(Outcome::CouldNotStart { reason });
    }
    let could_not_open = |what: &str, path: &Path, error: io::Error| Outcome::CouldNotStart {
        reason: format!("could not open {what} {}: {error}", path.display()),
    };
    let stdout = File::create(log).map_err(|error| could_not_open("the log", log, error))?;
    let stderr = match stderr_log {
        Some(path) => File::create(path).map_err(|error| could_not_open("the stderr log", path, error))?,
        None => stdout.try_clone().map_err(|error| could_not_open("the log", log, error))?,
    };
    let mut command = command_for(cmd, kept, extra, true);
    command.stdin(Stdio::null()).stdout(stdout).stderr(stderr);
    Ok(command)
}
