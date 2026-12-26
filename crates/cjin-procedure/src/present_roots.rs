use cjin_cases::RunnerConfig;
use cjin_repo::Repository;
use std::path::Path;

pub fn present_roots(repo: &dyn Repository, top: &Path, runners: &[RunnerConfig]) -> Result<(Vec<RunnerConfig>, Vec<String>), cjin_runner::RunFault> {
    let (paths, read) = crate::sparse_paths::sparse_paths(repo, top, None);
    read?;
    Ok(crate::split_roots::split_roots(runners, &paths.left_out, &paths.folders))
}
