//! `clean_version_output`: what a program prints when asked its version, run as a clean run runs its check.
//!
//! It starts a program, so it has no unit tests; the command it wraps is `probe_cmd`'s, tested there.
//! tests/run_check/reproduce.rs proves it on unix.

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::time::Duration;

use procio::{CleanRun, Cmd, Outcome, RunSpec};

use super::probe_cmd::probe_cmd;
use super::version_limit::VERSION_LIMIT;

/// Runs `probe_cmd`'s command for `program` with `args` through `procio::run_clean` under `clean`, so the probe gets
/// the environment the check gets: the clean run's kept variables, then `base`'s environment, with
/// `COREPACK_ENABLE_NETWORK=0` added and a scratch home of its own. Its stdout is written to `log`,
/// and given back when it exits 0. None when it could not start, ran past the limit, exited otherwise or `log` cannot
/// be read, and None at once off unix, where nothing is run.
pub(crate) fn clean_version_output(
    base: &Cmd,
    program: &OsStr,
    args: &[OsString],
    clean: &CleanRun,
    log: &Path,
) -> Option<String> {
    // Keeping stderr out of the log needs /bin/sh, which Windows lacks; read merged, a warning on stderr could be taken
    // for the version, so off unix the tool's version is recorded unreadable instead.
    if cfg!(not(unix)) {
        return None;
    }
    let probe = probe_cmd(base, program, args);
    // procio's logged run writes stdout and stderr to the one log, and a version is read from stdout alone, so a
    // shell starts the probe with its stderr sent to /dev/null; `exec` leaves the probe in the shell's place.
    let mut wrapped: Vec<OsString> = vec!["-c".into(), "exec \"$0\" \"$@\" 2>/dev/null".into(), probe.program];
    wrapped.extend(probe.args);
    let spec = RunSpec {
        limit: probe.timeout,
        hang_window: VERSION_LIMIT,
        kill_grace: Duration::from_secs(1),
        tick: Duration::from_millis(100),
        alive_every: None,
        ..RunSpec::new(Cmd { args: wrapped, cwd: probe.cwd, env: probe.env, ..Cmd::new("/bin/sh") }, log.to_path_buf())
    };
    match procio::run_clean(&spec, clean).outcome {
        Outcome::Exited { code: 0 } => std::fs::read(log).ok().map(|out| String::from_utf8_lossy(&out).into_owned()),
        _ => None,
    }
}
