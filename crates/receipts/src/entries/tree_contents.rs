use std::collections::BTreeMap;
use std::path::Path;

use ccvcslib::{GitVcs, RevisionEntry, RevisionEntryKind, Vcs};

use super::{content_from_tree, take_blob, EntriesError};
use crate::CoverEntry;

/// The covered entry of each of `tree`'s entries, in the same order. `known` holds blobs already read, by blob id;
/// every other file's and link's stored contents are read by one `stored_contents` question that asks for each blob
/// id once. Paths sharing a blob each get their own copy of its bytes (`take_blob`). A gitlink needs no contents: its
/// commit is in the tree.
pub(crate) fn tree_contents(
    repo: &Path,
    tree: &[RevisionEntry],
    mut known: BTreeMap<String, Vec<u8>>,
) -> Result<Vec<CoverEntry>, EntriesError> {
    let is_blob = |entry: &&RevisionEntry| entry.kind() != RevisionEntryKind::NestedRepository;
    let mut uses: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in tree.iter().filter(is_blob) {
        *uses.entry(entry.id.as_str()).or_default() += 1;
    }
    known.retain(|id, _| uses.contains_key(id.as_str()));
    let ids: Vec<String> = uses.keys().filter(|id| !known.contains_key(**id)).map(|id| (*id).to_owned()).collect();
    let read = GitVcs::default().stored_contents(repo, &ids)?;
    let mut held: BTreeMap<String, Vec<u8>> = ids.into_iter().zip(read).chain(known).collect();
    tree.iter()
        .map(|entry| {
            let blob = if is_blob(&entry) { take_blob(&mut held, &mut uses, &entry.id) } else { None };
            Ok(CoverEntry { path: entry.path.clone(), content: content_from_tree(entry, blob)? })
        })
        .collect()
}
