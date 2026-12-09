use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::EntriesError;

/// A blob reader (`ReadBlobs`) over git's stored contents in `repo`: the bytes of each id, in order, or
/// `EntriesError::Git` with what ccvcslib said for the whole call.
pub(crate) fn stored_blobs(repo: &Path) -> impl Fn(&[String]) -> Result<Vec<Vec<u8>>, EntriesError> + '_ {
    move |ids: &[String]| GitVcs::default().stored_contents(repo, ids).map_err(EntriesError::from)
}
