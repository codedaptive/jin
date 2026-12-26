use super::left_out_lines::left_out_lines;
use cjin_cases::RunnerConfig;
use cjin_repo::Repository;
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn init_left_out(
    repo: &dyn Repository, top: &Path, runners: &[RunnerConfig],
) -> Result<(Vec<RunnerConfig>, BTreeSet<String>, Vec<String>), cjin_runner::RunFault> {
    let left_out = repo.left_out_files(top).map_err(cjin_procedure::git_fault)?;
    let (kept, named) = cjin_procedure::present_roots(repo, top, runners).map_err(cjin_procedure::git_fault)?;
    let lines = left_out_lines(&named, &left_out);
    Ok((kept, left_out, lines))
}
