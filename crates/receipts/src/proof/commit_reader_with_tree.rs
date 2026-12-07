use std::cell::RefCell;
use std::path::Path;

use ccvcslib::RevisionEntry;

use super::CommitReader;

impl CommitReader {
    /// The reader over `tree`, a commit's listing already made, whose blobs are in `repo`'s object store.
    pub(crate) fn with_tree(repo: &Path, tree: Vec<RevisionEntry>) -> CommitReader {
        CommitReader { repo: repo.to_path_buf(), tree, read: RefCell::default() }
    }
}
