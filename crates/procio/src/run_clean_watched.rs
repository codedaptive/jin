//! `run_clean_watched`: `run_clean` with the watch of the started program given by the caller, so the traced run
//! can watch it its own way.
//!
//! No sibling unit tests: it starts a real program and makes and removes real folders, which a unit test may not.
//! It is proved through `run_clean` by the integration tests in `tests/run_clean_env.rs`, `tests/run_clean_home.rs`
//! and `tests/run_clean_stderr_log.rs`, which run on Windows too.

use std::io::{self, Write};
use std::process::Child;
use std::time::{Duration, Instant};

use crate::clean_run::CleanRun;
use crate::kept_env::kept_env;
use crate::make_scratch_home::make_scratch_home;
use crate::outcome::Outcome;
use crate::remove_scratch_home::remove_scratch_home;
use crate::run_report::RunReport;
use crate::scratch_env::scratch_env;
use crate::spawn_logged::spawn_logged;
use crate::RunSpec;

/// Runs `spec` as [`run_clean`](crate::run_clean) does (its doc says how), with `watch` in place of `watch_run`:
/// once the program has started, `watch` is called once with the spec, the child and the run's start, and must
/// return as `watch_run` does, after the run has ended and its tree is stopped, with the outcome and the tree's CPU
/// time. A program that could not start is never given to `watch`. The scratch home, when asked for, is removed
/// after `watch` returns.
pub(crate) fn run_clean_watched(
    spec: &RunSpec,
    clean: &CleanRun,
    watch: impl FnOnce(&RunSpec, &mut Child, Instant) -> (Outcome, Option<Duration>),
) -> RunReport {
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
        Ok(mut child) => watch(spec, &mut child, start),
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
