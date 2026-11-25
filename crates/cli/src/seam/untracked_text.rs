//! untracked_text: the untracked, not-ignored files git lists in a repository, as the text tn names paths by.
//! No sibling unit test: it runs git. The ZITs integration::init_verb_tests and declared_checks_integration
//! (declared_checks_tests.rs) cover it.
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

/// The untracked, not-ignored entries ccvcslib's `files` lists at `top`, in its order, less every entry holding
/// U+FFFD. ccvcslib decodes the listing lossily, and a name that is not UTF-8 cannot be named to the checks crate, so
/// it is dropped; a name that really holds U+FFFD is dropped with them.
pub(crate) fn untracked_text(top: &Path) -> Result<Vec<String>, SeamError> {
    let files = GitVcs::default().files(top).map_err(|e| seam_error_from_git(&e))?;
    Ok(files.untracked.into_iter().filter(|path| !path.contains('\u{FFFD}')).collect())
}
