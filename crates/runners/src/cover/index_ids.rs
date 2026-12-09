//! `index_ids`: the git index's object id for each path, from ccvcslib's `index_entries`.

use std::collections::BTreeMap;

use ccvcslib::{IndexEntry, RevisionEntryKind};

/// Each path of `entries` with the object id (lowercase hex) of its lowest-stage entry: a merged path has one entry
/// at stage 0, and an unmerged path one per stage, of which the lowest is the one `tracked_entries` takes a
/// path's kind from. The lowest stage is picked whatever order the entries come in. A nested repository is skipped:
/// it keys by its pin, not by this id. A path that is not UTF-8 is an error naming it.
pub(crate) fn index_ids(entries: &[IndexEntry]) -> Result<BTreeMap<String, String>, String> {
    let mut lowest: BTreeMap<String, (u8, String)> = BTreeMap::new();
    for entry in entries.iter().filter(|entry| entry.kind != RevisionEntryKind::NestedRepository) {
        let path = entry
            .path
            .to_str()
            .ok_or_else(|| format!("an index path is not UTF-8: {:?}", entry.path.to_string_lossy()))?;
        if lowest.get(path).is_none_or(|(stage, _)| entry.stage < *stage) {
            lowest.insert(path.to_owned(), (entry.stage, entry.id.0.clone()));
        }
    }
    Ok(lowest.into_iter().map(|(path, (_, id))| (path, id)).collect())
}
