use ccvcslib::{RevisionEntry, RevisionEntryKind};

use super::{path_string, EntriesError};
use crate::EntryContent;

/// What a tree entry holds, by its kind: a file or an executable file is its blob, carrying the entry's id as its
/// blob id; a link is its blob read as the target; a nested repository is a submodule at the entry's commit with
/// nothing uncommitted (a tree holds only commits). A file or link without its `blob` is `BadOutput`, and so is any
/// other kind (a folder, which has no content).
pub(crate) fn content_from_tree(entry: &RevisionEntry, blob: Option<Vec<u8>>) -> Result<EntryContent, EntriesError> {
    let missing = || EntriesError::BadOutput(format!("no blob read for {}", entry.path));
    match entry.kind() {
        RevisionEntryKind::File => Ok(EntryContent::file_with_id(false, blob.ok_or_else(missing)?, entry.id.clone())),
        RevisionEntryKind::ExecutableFile => {
            Ok(EntryContent::file_with_id(true, blob.ok_or_else(missing)?, entry.id.clone()))
        }
        RevisionEntryKind::Link => Ok(EntryContent::Link { target: path_string(&blob.ok_or_else(missing)?)? }),
        RevisionEntryKind::NestedRepository => {
            Ok(EntryContent::Submodule { commit: entry.id.clone(), uncommitted: Vec::new() })
        }
        // Unreachable on ccvcslib v0.2.0; covers v0.5.0's `Folder`, which has no content.
        #[allow(unreachable_patterns)]
        _ => Err(EntriesError::BadOutput(format!("a folder has no content: {}", entry.path))),
    }
}
