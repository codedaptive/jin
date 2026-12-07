//! wired_clean: what `ccjin clean` does through the receipts crate (spec s6 `ccjin clean`, s7).
//! No sibling unit test: it reads git and removes real files. The ZIT integration::clean_verb_tests proves it.
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

/// The store's logs and moved results files older than `max_age_ms` in the repository holding `folder`, removed by
/// `Store::sweep`, as paths relative to the repository's top (`.jin/...`), the logs first and then the moved results
/// files, each in name order. With no `.jin/` at the top there is nothing to sweep, and the store is not opened, since
/// opening it would make one.
pub(super) fn wired_clean(folder: &Path, max_age_ms: u64) -> Result<Vec<String>, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    if !top.join(".jin").is_dir() {
        return Ok(Vec::new());
    }
    let store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    Ok(store.sweep(max_age_ms, receipts::now_ms()).into_iter().map(|path| format!(".jin/{path}")).collect())
}
