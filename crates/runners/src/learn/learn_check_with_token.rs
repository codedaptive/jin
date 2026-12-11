use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use checks::Check;
use procio::CleanRun;
use receipts::{Outcome, Verdict};

use super::{collapse_folders, repo_relative, sort_reads, LearnRun};
use crate::cover::{covered_code_and_package_in, read_folder, way_finding_in, CoveredCode};
use crate::run::{run_check_with, RunToken, TokenAt};
use crate::{CheckRun, RunOptions, Watch};

type BeforeRun = (CoveredCode, Vec<String>, Result<BTreeSet<String>, String>);

pub fn learn_check_with_token(
    check: &Check,
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    token: &RunToken,
) -> LearnRun {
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
    let run = run_check_with(
        check, repo_root, log, scratch, watch, &options, Some(&package), false, TokenAt::Given(token), &|spec| {
            let traced_run = procio::run_traced(spec, &CleanRun::default());
            *traced.borrow_mut() = (traced_run.read, traced_run.unseen);
            traced_run.report
        },
    );
    let (read, unseen) = traced.into_inner();
    if run.report.is_none() {
        return LearnRun { run, left_out: Vec::new(), ignored: Vec::new(), unseen, read_error: None };
    }
    match way_finding.and_then(|way_finding| sorted(check, repo_root, &read, &package, &way_finding)) {
        Ok((left_out, ignored)) => LearnRun { run, left_out, ignored, unseen, read_error: None },
        Err(error) => LearnRun { run, left_out: Vec::new(), ignored: Vec::new(), unseen, read_error: Some(error) },
    }
}

fn before_run(check: &Check, repo_root: &Path) -> Result<BeforeRun, String> {
    let folder = read_folder(repo_root)?;
    let (before, package) = covered_code_and_package_in(&folder, check)?;
    Ok((before, package, way_finding_in(&folder, check)))
}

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
