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
use crate::run::{clean_version_output, versions_with, CheckRun, RunOptions, TokenAt, Watch};
use crate::text::RunLog;

#[allow(clippy::too_many_arguments)]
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
    let keep = reproduce_env(cfg!(windows), &check.caller_env);
    let inherited = |name: &str| kept_inherited(&keep, name, &|name| std::env::var_os(name));
    let clean = CleanRun { keep_env: Some(keep.clone()), scratch_home: true };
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
        TokenAt::In(&made.root),
        &|spec| {
            let mut spec = spec.clone();
            spec.cmd.env = homes.iter().cloned().chain(spec.cmd.env).collect();
            *versions.borrow_mut() = versions_with(
                check,
                &spec.cmd,
                &inherited,
                &|base, program, args| clean_version_output(base, program, args, &clean, &probe_log),
                &|path| std::fs::read_to_string(path).ok(),
            );
            procio::run_clean_measured(&spec, &clean)
        },
    );
    drop(made);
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
