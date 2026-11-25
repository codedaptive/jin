use ccvcslib::{RevisionEntry, RevisionEntryKind};

use super::{path_string, EntriesError};
use crate::EntryContent;

/// What a tree entry holds, by its kind: a file or an executable file is its blob, a link is its blob read as the
/// target, a nested repository is a submodule at the entry's commit with nothing uncommitted (a tree holds only
/// commits). A file or link without its `blob` is `BadOutput`.
pub(crate) fn content_from_tree(entry: &RevisionEntry, blob: Option<Vec<u8>>) -> Result<EntryContent, EntriesError> {
    let missing = || EntriesError::BadOutput(format!("no blob read for {}", entry.path));
    match entry.kind() {
        RevisionEntryKind::File => Ok(EntryContent::File { executable: false, bytes: blob.ok_or_else(missing)? }),
        RevisionEntryKind::ExecutableFile => {
            Ok(EntryContent::File { executable: true, bytes: blob.ok_or_else(missing)? })
        }
        RevisionEntryKind::Link => Ok(EntryContent::Link { target: path_string(&blob.ok_or_else(missing)?)? }),
        RevisionEntryKind::NestedRepository => {
            Ok(EntryContent::Submodule { commit: entry.id.clone(), uncommitted: Vec::new() })
        }
    }
}
