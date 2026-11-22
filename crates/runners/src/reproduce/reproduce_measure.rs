//! `reproduce_measure`: a plain measure run again at a named commit in a clean checkout, with the named numbers it
//! printed (spec s14, s15).
//!
//! No sibling unit tests: it runs git and the measure, and removes real folders, which a unit test may not. It is
//! proved by `tests/run_check/reproduce.rs`.

use std::path::Path;

use checks::{Check, MeasureNumber};
use procio::CleanRun;

use super::checkout_at::checkout_at;
use super::not_run::not_run;
use super::reproduce_env::reproduce_env;
use crate::measure::{run_measure_with, MeasureRun};
use crate::run::{CheckRun, RunOptions, Watch};

/// Runs `check` at `commit` of the repository at `repo_root` as `reproduce` does, and reads the `numbers` it names
/// from what the run printed as `run_measure` does.
///
/// As for `reproduce`: the run happens in a clean checkout of the commit made in a new folder under `scratch`, keeping
/// only the variables `reproduce_env` lists, with a scratch home; the log is the caller's and stays; the folder is
/// removed whatever the outcome, so `results_file` is always `None`. A commit `reproduce` refuses, or a checkout that
/// cannot be made, is `broken` with the reason, nothing runs (`report` `None`) and there are no numbers. Never
/// `proven` without a run.
///
/// A measure is run as a `command` check, and when it exits `measure_outcome` reads the outcome and the numbers from
/// its log. A check of another kind runs as `reproduce` would run it, with no numbers.
pub fn reproduce_measure(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    commit: &str,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
) -> MeasureRun {
    let made = match checkout_at(repo_root, commit, scratch) {
        Ok(made) => made,
        Err(reason) => return MeasureRun { run: not_run(reason), numbers: Vec::new() },
    };
    let clean = CleanRun { keep_env: Some(reproduce_env()), scratch_home: true };
    let measure = run_measure_with(
        check,
        numbers,
        &made.checkout,
        log,
        &made.root.join("scratch"),
        watch,
        &RunOptions::default(),
        &|spec| procio::run_clean(spec, &clean),
    );
    drop(made);
    MeasureRun { run: CheckRun { results_file: None, ..measure.run }, ..measure }
}
