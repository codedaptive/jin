use cjin_cases::RunnerConfig;
use cjin_repo::Repository;
use std::path::Path;

pub fn present_roots(repo: &dyn Repository, top: &Path, runners: &[RunnerConfig]) -> Result<(Vec<RunnerConfig>, Vec<String>), String> {
    let (left_out, _, folders) = crate::sparse_paths::sparse_paths(repo, top)?;
    Ok(crate::split_roots::split_roots(runners, &left_out, &folders))
}
