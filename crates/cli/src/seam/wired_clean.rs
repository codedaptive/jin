use super::open_store_at::open_store_at;
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use ccvcslib::{GitVcs, Vcs};
use receipts::{SweepFailure, Swept};
use std::path::Path;

pub(super) fn wired_clean(folder: &Path, max_age_ms: u64) -> Result<Swept, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    if !top.join(".jin").is_dir() {
        return Ok(Swept::default());
    }
    let store = open_store_at(&top)?;
    let swept = store.sweep_report(max_age_ms, receipts::now_ms());
    Ok(Swept {
        removed: swept.removed.into_iter().map(|path| format!(".jin/{path}")).collect(),
        failed: swept
            .failed
            .into_iter()
            .map(|SweepFailure { path, why }| SweepFailure { path: format!(".jin/{path}"), why })
            .collect(),
    })
}
