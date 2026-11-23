//! `reproduce_measure_and_versions`: a plain measure run again at a named commit in a clean checkout, with the named
//! numbers it printed (spec s14, s15) and the tool versions its run records (spec s7).
//!
//! No sibling unit tests: it runs git, the measure and the version probes, and removes real folders, which a unit
//! test may not. It is proved by `tests/run_check/reproduce.rs`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use checks::{Check, MeasureNumber};
use procio::CleanRun;

use super::checkout_at::checkout_at;
use super::kept_inherited::kept_inherited;
use super::not_run::not_run;
use super::reproduce_env::reproduce_env;
use crate::measure::{run_measure_with, MeasureRun};
use crate::run::{clean_version_output, versions_with, CheckRun, RunOptions, Watch};

/// Runs `check` at `commit` of the repository at `repo_root` as `reproduce` does, reads the `numbers` it names from
/// what the run printed, and gives its tool versions (spec s7, the receipt's `tools`).
///
/// As for `reproduce`: the run happens in a clean checkout of the commit made in a new folder under `scratch`, keeping
/// only the variables `reproduce_env` lists, with a scratch home; the log is the caller's and stays; the folder is
/// removed whatever the outcome, so `results_file` is always `None`. A commit `reproduce` refuses, or a checkout that
/// cannot be made, is `broken` with the reason, nothing runs (`report` `None`), and there are no numbers and no
/// versions. Never `proven` without a run.
///
/// A measure is run as a `command` check, and when it exits `measure_outcome` reads the outcome and the numbers from
/// its log. A check of another kind runs as `reproduce` would run it, with no numbers.
///
/// The versions are asked just before the program starts, in the checkout and the way the run is started: each probe
/// is a clean run of its own, with the same kept variables, a scratch home of its own and the run's environment plus
/// `COREPACK_ENABLE_NETWORK=0`, so the tools are looked for as the commit's run looks for them.
/// A runner's probe reads only the kept variables of Tensile's environment, so Tensile's own `RUSTC`, which the run
/// does not keep, never names cargo's `rustc`; the check's own `RUSTC` still does. A check gets its runner's versions
/// and its declared `tools`' versions, as `run_measure_and_versions` does; a run that never starts gives an empty map.
pub fn reproduce_measure_and_versions(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    commit: &str,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
) -> (MeasureRun, BTreeMap<String, String>) {
    let made = match checkout_at(repo_root, commit, scratch) {
        Ok(made) => made,
        Err(reason) => return (MeasureRun { run: not_run(reason), numbers: Vec::new() }, BTreeMap::new()),
    };
    let keep = reproduce_env();
    let inherited = |name: &str| kept_inherited(&keep, name, &|name| std::env::var_os(name));
    let clean = CleanRun { keep_env: Some(keep.clone()), scratch_home: true };
    // Inside the folder removed with the checkout, outside the checkout itself, so the run never sees it.
    let probe_log = made.root.join("version-probe.log");
    let versions = RefCell::new(BTreeMap::new());
    let measure = run_measure_with(
        check,
        numbers,
        &made.checkout,
        log,
        &made.root.join("scratch"),
        watch,
        &RunOptions::default(),
        &|spec| {
            *versions.borrow_mut() = versions_with(check, &spec.cmd, &inherited, &|base, program, args| {
                clean_version_output(base, program, args, &clean, &probe_log)
            });
            procio::run_clean(spec, &clean)
        },
    );
    drop(made);
    (MeasureRun { run: CheckRun { results_file: None, ..measure.run }, ..measure }, versions.into_inner())
}
