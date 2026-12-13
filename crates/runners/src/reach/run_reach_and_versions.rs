use std::collections::BTreeMap;
use std::path::Path;

use checks::Check;

use super::run_reach_or_reason::run_reach_or_reason;
use crate::run::{CheckRun, RunOptions, Watch};

pub fn run_reach_and_versions(
    check: &Check,
    files: &[String],
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
) -> Option<(CheckRun, BTreeMap<String, String>)> {
    run_reach_or_reason(check, files, repo_root, log, scratch, watch, options)
        .ok()
        .and_then(|(run, versions, fell_back)| fell_back.is_none().then_some((run, versions)))
}
