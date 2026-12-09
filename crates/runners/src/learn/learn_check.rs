//! `learn_check`: a learning run of one check (spec s8, "A learning run").
//!
//! No sibling unit tests: it starts a real program. Its decisions are its pure parts' (`repo_relative`,
//! `sort_reads`, `collapse_folders`), each with its own tests; it is proved by the ZIT `tests/run_check/learn.rs`.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use checks::Check;
use procio::CleanRun;
use receipts::{Outcome, Verdict};

use super::{collapse_folders, repo_relative, sort_reads, LearnRun};
use crate::cover::{covered_code_and_package_in, read_folder, way_finding_in, CoveredCode};
use crate::run::run_check_with;
use crate::{CheckRun, RunOptions, Watch};

/// What one read of the folder before the run gives: the covered code the run is keyed on, the package cover's
/// paths, and the runner's way-finding files or the error of reading them.
type BeforeRun = (CoveredCode, Vec<String>, Result<BTreeSet<String>, String>);

/// Runs `check` once, whole, as `run_check` builds its run (its command, `env` and folder, from `repo_root`, the
/// repository's top, its output logged to `log`, stopped as hung after the check's `idle_secs` of no output with its
/// whole process tree idle, watched with the tick, grace, alive line and pass-through `watch` gives), started by
/// `procio::run_traced` with the environment inherited: no narrowing to named tests, no rerun of failing tests, no
/// receipt written. One read of the folder before the run gives the covered code the run is keyed on, the package
/// cover and the runner's way-finding files (spec s8 item 3), so a run that edits its own manifests is sorted against
/// the manifests as they stood when it started. A before-read that fails (the folder, the covered code or the package
/// cover) starts nothing: the run is `broken`, "could not read the covered code: <error>", with every other field
/// empty. An earlier JUnit results file is moved into the repository's store before the run, as `ccjin run` does, its
/// new path on `run.moved_results`: the one thing a learning run may leave there. After the run, one read of the
/// folder gives the tracked paths, and the tracked paths the run read are sorted against the check's cover, the
/// before-run package cover and way-finding files (`sort_reads`), a folder read whole named once (`collapse_folders`);
/// a way-finding error, or the after-run read's error, is `read_error`. A run that never starts (`run.report` is
/// `None`) has no traced reads: the folder is not read after it, `left_out` and `ignored` are empty, `read_error` is
/// `None`, `unseen` is as traced and its verdict is as given.
pub fn learn_check(check: &Check, repo_root: &Path, log: &Path, scratch: &Path, watch: &Watch) -> LearnRun {
    let (before, package, way_finding) = match before_run(check, repo_root) {
        Ok(read) => read,
        Err(error) => {
            let outcome = Outcome {
                verdict: Verdict::Broken,
                reason: format!("could not read the covered code: {error}"),
                exit_code: None,
            };
            let run = CheckRun { outcome, ..CheckRun::default() };
            return LearnRun { run, left_out: Vec::new(), ignored: Vec::new(), unseen: Vec::new(), read_error: None };
        }
    };
    let options = RunOptions { before: Some(before), ..RunOptions::default() };
    let traced = RefCell::new((BTreeSet::new(), Vec::new()));
    let run = run_check_with(check, repo_root, log, scratch, watch, &options, Some(&package), false, &|spec| {
        let traced_run = procio::run_traced(spec, &CleanRun::default());
        *traced.borrow_mut() = (traced_run.read, traced_run.unseen);
        traced_run.report
    });
    let (read, unseen) = traced.into_inner();
    if run.report.is_none() {
        return LearnRun { run, left_out: Vec::new(), ignored: Vec::new(), unseen, read_error: None };
    }
    match way_finding.and_then(|way_finding| sorted(check, repo_root, &read, &package, &way_finding)) {
        Ok((left_out, ignored)) => LearnRun { run, left_out, ignored, unseen, read_error: None },
        Err(error) => LearnRun { run, left_out: Vec::new(), ignored: Vec::new(), unseen, read_error: Some(error) },
    }
}

/// The one read of the folder before the run, its covered code and package cover from `covered_code_and_package_in`.
/// The package cover is resolved here, not after the run, because a manifest's bytes are read from disk when asked
/// (a left-out one as the index (git) or `@` (jj) holds it), and the run may change them; the run's after-run hash
/// rereads these same paths.
fn before_run(check: &Check, repo_root: &Path) -> Result<BeforeRun, String> {
    let folder = read_folder(repo_root)?;
    let (before, package) = covered_code_and_package_in(&folder, check)?;
    Ok((before, package, way_finding_in(&folder, check)))
}

/// The run's reads sorted into (left out, ignored) against the tracked paths of one read of the folder taken now and
/// the before-run `package` cover and `way_finding` files; the error of that folder read, as given.
fn sorted(
    check: &Check,
    repo_root: &Path,
    read: &BTreeSet<PathBuf>,
    package: &[String],
    way_finding: &BTreeSet<String>,
) -> Result<(Vec<String>, Vec<String>), String> {
    let folder = read_folder(repo_root)?;
    let paths = repo_relative(read, repo_root, &|path| std::fs::canonicalize(path).ok());
    let (left_out, ignored) = sort_reads(&paths, &folder.tracked, check, package, way_finding);
    Ok((collapse_folders(&left_out, &folder.tracked), ignored.into_iter().collect()))
}
