use std::path::Path;

use ccvcslib::{GitVcs, Revision, Vcs};

use super::CommitReader;
use crate::entries::EntriesError;

impl CommitReader {
    /// The reader over the tree of `commit` in `repo`, listed once with no blob read. `commit` is an object id: a name
    /// such as `HEAD` is refused by `files_at_revision` and is `EntriesError::Git`, and git failing to list the tree is
    /// an `EntriesError`.
    pub fn new(repo: &Path, commit: &str) -> Result<CommitReader, EntriesError> {
        Ok(CommitReader::with_tree(repo, GitVcs::default().files_at_revision(repo, &Revision(commit.to_owned()))?))
    }
}
