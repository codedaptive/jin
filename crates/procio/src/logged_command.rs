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

/// Creates or truncates `log` and returns the command for `cmd`, not yet started, with stdin null and stdout on the
/// log. With `stderr_log` `None`, stderr goes on the log too: the two share one file description, so their lines
/// interleave in the order written. With `Some(path)`, `path` is created or truncated and stderr goes there alone,
/// so the log holds stdout only; a path equal to `log` is `CouldNotStart`, since two writers each truncating one
/// file would corrupt it. The processes the program starts inherit both, so every one that keeps the inherited
/// stdout and stderr writes into the same files; one that points them elsewhere does not. `kept` and `extra` shape
/// the environment as `command_for` says. On unix the program leads a process group of its own, so the tree can
/// also be stopped as a group when a stop by pid misses one. On Windows `command_for` starts it suspended: the
/// Windows `watch_run` puts it in a job object, then resumes it (the traced run's `watch_traced` puts it in the job,
/// loads the tracer's library into it, then resumes it), so it cannot start a process outside the job. A log or
/// stderr log that cannot be opened is `CouldNotStart` naming it.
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
