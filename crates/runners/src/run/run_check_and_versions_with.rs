use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use checks::Check;

use super::run_check_with::run_check_with;
use super::versions_for::versions_for;
use super::{CheckRun, RunOptions, TokenAt, Watch};

pub(crate) fn run_check_and_versions_with(
    check: &Check,
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
    rerun: bool,
) -> (CheckRun, BTreeMap<String, String>) {
    let versions = RefCell::new(BTreeMap::new());
    let run = run_check_with(check, repo_root, log, scratch, watch, options, None, rerun, TokenAt::Store, &|spec| {
        *versions.borrow_mut() = versions_for(check, &spec.cmd);
        procio::run_logged_measured(spec)
    });
    (run, versions.into_inner())
}
