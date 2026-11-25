//! untracked_text: the untracked, not-ignored files git lists in a repository, as the text ccjin names paths by.
//! No sibling unit test: it runs git. The ZITs untracked_text_integration (untracked_text_tests.rs) and
//! integration::init_verb_tests cover it.
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

/// The untracked, not-ignored entries ccvcslib's `untracked_entries` lists at `top`, in its order, less (on unix) every name
/// that is not valid UTF-8: such a name cannot be named to the checks crate. A name that really holds U+FFFD is kept.
/// Off unix a non-UTF-8 name fails `untracked_entries` whole, and `seam_error_from_git` makes that Broke (exit 5), so
/// the verb stops rather than leave the file out.
pub(crate) fn untracked_text(top: &Path) -> Result<Vec<String>, SeamError> {
    let entries = GitVcs::default().untracked_entries(top).map_err(|e| seam_error_from_git(&e))?;
    Ok(entries.into_iter().filter_map(|path| path.into_os_string().into_string().ok()).collect())
}
