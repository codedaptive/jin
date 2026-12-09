//! `reproduce_with_cargo_home`: a plain measure run again at a named commit in a clean checkout, with the named
//! numbers it printed (spec s14, s15) and the tool versions its run records (spec s7), given the cargo home to use
//! when Jin's environment sets none.
//!
//! No sibling unit tests: it runs git, the measure and the version probes, and removes real folders, which a unit
//! test may not. It is proved by `tests/run_check/reproduce.rs` and `tests/reproduce_rustup/main.rs`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use checks::{Check, MeasureNumber};
use procio::CleanRun;

use super::checkout_at::checkout_at;
use super::kept_inherited::kept_inherited;
use super::not_run::not_run;
use super::reproduce_env::reproduce_env;
use super::rustup_homes::rustup_homes;
use crate::cargo::offline_cold_cache;
use crate::measure::{run_measure_with, MeasureRun};
use crate::run::{clean_version_output, versions_with, CheckRun, RunOptions, Watch};
use crate::text::RunLog;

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
/// drive, `HOMEDRIVE` and `HOMEPATH`). `RUSTUP_HOME` is kept when set, and otherwise set to the real home's
/// `.rustup` when it exists, so a rustup proxy finds its toolchains. `CARGO_HOME` is kept when set; otherwise it is
/// `cargo_home`. A `CARGO_HOME` derived here is never the real home's `.cargo`, which can hold credentials. Both go
/// to the run and its probes (`rustup_homes`); the check's own `env` still wins over them.
///
/// A run that failed or broke while any line of its log shows that cargo was offline is `broken`
/// (`offline_cold_cache`, which the cargo reader also applies): with no network its cold cache could not be filled,
/// so the run says nothing about the code. The reason names how to fill the cache this run used: the check's own
/// `CARGO_HOME`, else Jin's, else the one the run was given. The cargo reader may already have ended the reason with
/// a hint naming the cargo home the cargo reader used, or saying none of `CARGO_HOME`, `HOME` and `USERPROFILE` is
/// set; this replaces it.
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
/// is a clean run of its own, with the same kept variables, a scratch home of its own and the run's environment
/// (the rustup homes included) plus `COREPACK_ENABLE_NETWORK=0`, so the tools are looked for as the commit's run
/// looks for them.
/// A runner's probe reads only the kept variables of Jin's environment, so Jin's own `RUSTC`, which the run
/// does not keep, never names cargo's `rustc`; the check's own `RUSTC` still does. A check gets its runner's versions
/// and its declared `tools`' versions, as `run_measure_and_versions` does; a run that never starts gives an empty map.
/// The runner's `probe_plan` reads the checkout's own files, so the commit's lock decides whether a launcher's
/// pytest is pinned.
#[allow(clippy::too_many_arguments)] // the public form's seven, and the cargo home it passes
pub(crate) fn reproduce_with_cargo_home(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    commit: &str,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    cargo_home: &Path,
) -> (MeasureRun, BTreeMap<String, String>) {
    let made = match checkout_at(repo_root, commit, scratch) {
        Ok(made) => made,
        Err(reason) => return (MeasureRun { run: not_run(reason), numbers: Vec::new() }, BTreeMap::new()),
    };
    let keep = reproduce_env(cfg!(windows));
    let inherited = |name: &str| kept_inherited(&keep, name, &|name| std::env::var_os(name));
    let clean = CleanRun { keep_env: Some(keep.clone()), scratch_home: true };
    // Jin's own real home: `HOME` is not on the keep list, so it is read directly.
    let real_home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let (rustup_home, jin_cargo) = rustup_homes(
        &|name| std::env::var_os(name),
        real_home.as_deref(),
        &|path: &Path| path.is_dir(),
        cargo_home,
    );
    let homes: Vec<(OsString, OsString)> = rustup_home
        .map(|value| ("RUSTUP_HOME".into(), value))
        .into_iter()
        .chain([("CARGO_HOME".into(), jin_cargo.clone())])
        .collect();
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
            // The homes go first so the check's own `env`, applied after them in order, still wins.
            let mut spec = spec.clone();
            spec.cmd.env = homes.iter().cloned().chain(spec.cmd.env).collect();
            *versions.borrow_mut() = versions_with(
                check,
                &spec.cmd,
                &inherited,
                &|base, program, args| clean_version_output(base, program, args, &clean, &probe_log),
                &|path| std::fs::read_to_string(path).ok(),
            );
            procio::run_clean(&spec, &clean)
        },
    );
    drop(made);
    // The cargo home the run used: the check's own when it sets one, since it wins in the run; else the one
    // `rustup_homes` gave the run (Jin's, else `cargo_home`).
    let run_cargo_home = check.env.get("CARGO_HOME").map(OsStr::new).unwrap_or(&jin_cargo);
    let outcome = offline_cold_cache(measure.run.outcome, &RunLog::file(log), Some(run_cargo_home));
    (
        MeasureRun {
            run: CheckRun { outcome, results_file: None, moved_results: None, ..measure.run },
            numbers: measure.numbers,
        },
        versions.into_inner(),
    )
}
