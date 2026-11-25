use std::path::Path;

use ccvcslib::{GitVcs, RevisionEntry, RevisionEntryKind, Vcs};

use super::{content_from_tree, EntriesError};
use crate::CoverEntry;

/// The covered entry of each of `tree`'s entries, in the same order, with every file's and link's stored contents
/// read by one `stored_contents` question. A gitlink needs no contents: its commit is in the tree.
pub(crate) fn tree_contents(repo: &Path, tree: &[RevisionEntry]) -> Result<Vec<CoverEntry>, EntriesError> {
    let is_blob = |entry: &&RevisionEntry| entry.kind() != RevisionEntryKind::NestedRepository;
    let ids: Vec<String> = tree.iter().filter(is_blob).map(|entry| entry.id.clone()).collect();
    let mut blobs = GitVcs::default().stored_contents(repo, &ids)?.into_iter();
    tree.iter()
        .map(|entry| {
            let blob = if is_blob(&entry) { blobs.next() } else { None };
            Ok(CoverEntry { path: entry.path.clone(), content: content_from_tree(entry, blob)? })
        })
        .collect()
}
