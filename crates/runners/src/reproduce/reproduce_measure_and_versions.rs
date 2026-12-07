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

/// Runs `check` at `commit` of the repository `repo_root` is in, in a clean checkout made in a new folder under
/// `scratch`, its whole output logged to `log`, watched as `watch` says and stopped at the check's limit; reads the
/// `numbers` it names from what the run printed, and gives its tool versions (spec s7, the receipt's `tools`).
///
/// The clean checkout is a `git clone --shared` of the repository `repo_root` is in (its objects borrowed from the
/// source repository through alternates for the run's length) with the commit checked out: that commit's tracked
/// files only, so nothing untracked, ignored or uncommitted in the working folder reaches the run. Submodules are
/// not initialised (that could reach the network), so a cover holding a submodule sees it not checked out. The
/// program keeps only the variables `reproduce_env` lists, and gets a scratch home from procio (`HOME`, the `XDG_*`
/// homes, `TMPDIR`, and on Windows `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `TEMP`, `TMP` and, for a home on a
/// drive, `HOMEDRIVE` and `HOMEPATH`).
///
/// The log is the caller's and stays. The folder made under `scratch` is removed whatever the outcome, and with it
/// any JUnit results file the run wrote in the checkout and any earlier one moved into the checkout's own
/// `.jin/moved-results/`, so `results_file` and `moved_results` are always `None`. A commit that is empty,
/// starts with `-` or holds whitespace or a control character, one the repository does not have, or a checkout that
/// cannot be made is `broken` with the reason, nothing runs (`report` `None`), and there are no numbers and no
/// versions. Never `proven` without a run.
///
/// A measure is run as a `command` check, and when it exits `measure_outcome` reads the outcome and the numbers from
/// its log. A check of another kind runs as `run_check` would run it, its failing tests rerun once in the checkout,
/// with no numbers.
///
/// The versions are asked just before the program starts, in the checkout and the way the run is started: each probe
/// is a clean run of its own, with the same kept variables, a scratch home of its own and the run's environment plus
/// `COREPACK_ENABLE_NETWORK=0`, so the tools are looked for as the commit's run looks for them.
/// A runner's probe reads only the kept variables of Jin's environment, so Jin's own `RUSTC`, which the run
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
    let keep = reproduce_env(cfg!(windows));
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
        None,
        true,
        &|spec| {
            *versions.borrow_mut() = versions_with(check, &spec.cmd, &inherited, &|base, program, args| {
                clean_version_output(base, program, args, &clean, &probe_log)
            }, true);
            procio::run_clean(spec, &clean)
        },
    );
    drop(made);
    (
        MeasureRun { run: CheckRun { results_file: None, moved_results: None, ..measure.run }, ..measure },
        versions.into_inner(),
    )
}
