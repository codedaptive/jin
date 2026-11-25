//! `run_clean`: a logged run with an allowed list of inherited variables and a scratch home (spec s14).
//!
//! No sibling unit tests: it starts a real program and makes and removes real folders, which a unit test may not.
//! Its pure parts (`kept_env`, `scratch_env`, `command_for`) have their own; it is proved by the integration tests
//! in `tests/run_clean_env.rs`, `tests/run_clean_home.rs` and `tests/run_clean_stderr_log.rs`, and on Windows
//! `tests/run_logged_windows.rs`.

use std::io::{self, Write};
use std::time::Instant;

use crate::clean_run::CleanRun;
use crate::kept_env::kept_env;
use crate::make_scratch_home::make_scratch_home;
use crate::outcome::Outcome;
use crate::remove_scratch_home::remove_scratch_home;
use crate::run_report::RunReport;
use crate::scratch_env::scratch_env;
use crate::spawn_logged::spawn_logged;
use crate::watch_run::watch_run;
use crate::RunSpec;

/// Runs `spec` as [`run_logged`](crate::run_logged) does (the log, the hang watch, the limit, the tree stop, the
/// report), with the environment `clean` asks for. The program's environment is built in this order: the inherited
/// variables on `clean.keep_env` (all of them when it is `None`; on Windows names match ignoring ASCII case), then the
/// scratch-home variables (`HOME`, the `XDG_*` homes and `TMPDIR`, and on Windows `USERPROFILE` and the other
/// profile variables, see `scratch_env`) when `clean.scratch_home` is set, then `cmd.env_remove`, then `cmd.env`;
/// a later step wins over an earlier one.
///
/// The scratch home is made before the program starts; one that cannot be made is `CouldNotStart` naming the error,
/// and nothing runs. It is removed when the run returns, whatever the outcome: `watch_run` has already stopped the
/// tree by then (on unix all but leftovers it could not find, see its doc; on Windows the whole job), so nothing of
/// the run should still write there.
/// A home that cannot be removed is named in one line on stderr and the run's report is still returned.
/// The log and the stderr log are the caller's paths, never inside the scratch home, so the evidence outlives the
/// cleanup.
pub fn run_clean(spec: &RunSpec, clean: &CleanRun) -> RunReport {
    let start = Instant::now();
    let home = if clean.scratch_home {
        match make_scratch_home() {
            Ok(home) => Some(home),
            Err(error) => {
                let reason = format!("could not make the scratch home: {error}");
                return RunReport { outcome: Outcome::CouldNotStart { reason }, wall: start.elapsed(), cpu: None };
            }
        }
    } else {
        None
    };
    let kept = clean.keep_env.as_ref().map(|keep| kept_env(keep, std::env::vars_os(), cfg!(windows)));
    let extra = home.as_deref().map(scratch_env).unwrap_or_default();
    let (outcome, cpu) = match spawn_logged(&spec.cmd, &spec.log, spec.stderr_log.as_deref(), kept.as_deref(), &extra)
    {
        Ok(mut child) => watch_run(spec, &mut child, start),
        Err(outcome) => (outcome, None),
    };
    if let Some(home) = home {
        if let Err(error) = remove_scratch_home(&home) {
            // Not `eprintln!`: it panics when stderr is closed, and the report must still be returned.
            let _ = writeln!(io::stderr(), "could not remove the scratch home {}: {error}", home.display());
        }
    }
    RunReport { outcome, wall: start.elapsed(), cpu }
}
