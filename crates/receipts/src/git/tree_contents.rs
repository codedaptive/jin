use std::path::Path;

use super::{content_from_tree, read_blobs, TreeEntry};
use crate::entries::EntriesError;
use crate::CoverEntry;

/// The covered entry of each of `tree`'s entries, in the same order, with every file's and link's blob read by one
/// `cat-file`. A gitlink needs no blob: its commit is in the tree.
pub(crate) fn tree_contents(repo: &Path, tree: &[TreeEntry]) -> Result<Vec<CoverEntry>, EntriesError> {
    let is_blob = |entry: &&TreeEntry| entry.mode != "160000";
    let oids: Vec<String> = tree.iter().filter(is_blob).map(|entry| entry.oid.clone()).collect();
    let mut blobs = read_blobs(repo, &oids)?.into_iter();
    tree.iter()
        .map(|entry| {
            let blob = if is_blob(&entry) { blobs.next() } else { None };
            Ok(CoverEntry { path: entry.path.clone(), content: content_from_tree(entry, blob)? })
        })
        .collect()
}
