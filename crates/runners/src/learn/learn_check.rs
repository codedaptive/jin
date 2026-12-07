//! `learn_check`: a learning run of one check (spec s8, "A learning run").
//!
//! No sibling unit tests: it starts a real program. Its decisions are its pure parts' (`repo_relative`,
//! `sort_reads`, `collapse_folders`), each with its own tests; it is proved by the ZIT `tests/run_check/learn.rs`.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use checks::{package_cover, Check, Cover};
use procio::CleanRun;

use super::{collapse_folders, repo_relative, sort_reads, LearnRun};
use crate::cover::{read_folder, way_finding_in, EntriesReader};
use crate::run::run_check_with;
use crate::{RunOptions, Watch};

/// Runs `check` once, whole, as `run_check` builds its run (its command, `env` and folder, from `repo_root`, the
/// repository's top, its output logged to `log`, stopped as hung after the check's `idle_secs` of no output with its
/// whole process tree idle, watched with the tick, grace, alive line and pass-through `watch` gives), started by
/// `procio::run_traced` with the environment inherited: no narrowing to named tests, no rerun of failing tests, no
/// receipt written. An earlier JUnit results file is moved into the repository's store before the run, as `ccjin run`
/// does, its new path on `run.moved_results`: the one thing a learning run may leave there. After the run, one read of
/// the folder gives the tracked paths, the package cover and the runner's way-finding files, and the tracked paths the
/// run read are sorted against the check's cover (`sort_reads`), a folder read whole named once (`collapse_folders`).
/// A run that never starts (`run.report` is `None`) read nothing: the folder is not read, `left_out` and `ignored` are
/// empty, `read_error` is `None`, `unseen` is as traced and its verdict is as given.
pub fn learn_check(check: &Check, repo_root: &Path, log: &Path, scratch: &Path, watch: &Watch) -> LearnRun {
    let traced = RefCell::new((BTreeSet::new(), Vec::new()));
    let run = run_check_with(check, repo_root, log, scratch, watch, &RunOptions::default(), false, &|spec| {
        let traced_run = procio::run_traced(spec, &CleanRun::default());
        *traced.borrow_mut() = (traced_run.read, traced_run.unseen);
        traced_run.report
    });
    let (read, unseen) = traced.into_inner();
    if run.report.is_none() {
        return LearnRun { run, left_out: Vec::new(), ignored: Vec::new(), unseen, read_error: None };
    }
    match sorted(check, repo_root, &read) {
        Ok((left_out, ignored)) => LearnRun { run, left_out, ignored, unseen, read_error: None },
        Err(error) => LearnRun { run, left_out: Vec::new(), ignored: Vec::new(), unseen, read_error: Some(error) },
    }
}

/// The run's reads sorted into (left out, ignored), from one read of the folder taken now; the error of the folder
/// read, the package cover or the way-finding read, as given.
fn sorted(
    check: &Check,
    repo_root: &Path,
    read: &BTreeSet<PathBuf>,
) -> Result<(Vec<String>, Vec<String>), String> {
    let folder = read_folder(repo_root)?;
    let package = match check.cover {
        Cover::Package(_) => package_cover(check, &EntriesReader::at(repo_root, &folder.entries))?,
        _ => Vec::new(),
    };
    let way_finding = way_finding_in(&folder, check)?;
    let paths = repo_relative(read, repo_root, &|path| std::fs::canonicalize(path).ok());
    let (left_out, ignored) = sort_reads(&paths, &folder.tracked, check, &package, &way_finding);
    Ok((collapse_folders(&left_out, &folder.tracked), ignored.into_iter().collect()))
}
