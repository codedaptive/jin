use std::path::{Path, PathBuf};

use checks::Check;

use super::run_shared_builds_with::run_shared_builds_with;
use super::SharedBuild;
use crate::Watch;

pub fn run_shared_builds(
    checks: &[Check],
    repo_root: &Path,
    watch: &Watch,
    log: &dyn Fn(&[String]) -> PathBuf,
) -> Vec<SharedBuild> {
    run_shared_builds_with(checks, repo_root, watch, log, &procio::run_logged_measured)
}
