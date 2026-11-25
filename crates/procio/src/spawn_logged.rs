//! `spawn_logged`: start a program with its whole output going to a log file.
//!
//! No sibling unit tests: it starts the program, which a unit test may not. Its parts (`command_for`,
//! `spawn_error_outcome`) have their own; it is proved by the integration tests in `tests/run_logged.rs`,
//! `tests/run_clean_env.rs` and `tests/run_clean_home.rs`, and on Windows `tests/run_logged_windows.rs`.

use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::Path;
use std::process::{Child, Stdio};

use crate::command_for::command_for;
use crate::outcome::Outcome;
use crate::spawn_error_outcome::spawn_error_outcome;
use crate::Cmd;

/// Creates or truncates `log` and starts `cmd` with stdin null and stdout and stderr both on the log. The two share
/// one file description, so their lines interleave in the order written. The processes the program starts inherit
/// both, so every one that keeps the inherited stdout and stderr writes into the log too; one that points them
/// elsewhere does not. `kept` and `extra` shape the environment as `command_for` says. On unix the program leads a
/// process group of its own, so the tree can also be stopped as a group when a stop by pid misses one. On Windows
/// it starts suspended: the Windows `watch_run` puts it in a job object, then resumes it, so it cannot start a
/// process outside the job. A log that cannot be opened is `CouldNotStart` naming it; a spawn error is read by
/// `spawn_error_outcome`.
pub(crate) fn spawn_logged(
    cmd: &Cmd,
    log: &Path,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
) -> Result<Child, Outcome> {
    let could_not_open = |error: io::Error| Outcome::CouldNotStart {
        reason: format!("could not open the log {}: {error}", log.display()),
    };
    let stdout = File::create(log).map_err(could_not_open)?;
    let stderr = stdout.try_clone().map_err(could_not_open)?;
    let mut command = command_for(cmd, kept, extra, true);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(windows_sys::Win32::System::Threading::CREATE_SUSPENDED);
    }
    command
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .spawn()
        .map_err(|error| spawn_error_outcome(cmd, &error))
}
