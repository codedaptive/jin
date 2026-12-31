use cjin_repo::Repository;
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn tracked_files(
    repo: &dyn Repository, top: &Path, left_out: &BTreeSet<String>,
) -> Result<BTreeSet<String>, cjin_runner::RunFault> {
    if left_out.is_empty() {
        return Ok(BTreeSet::new());
    }
    Ok(repo.files(top)?.tracked)
}
