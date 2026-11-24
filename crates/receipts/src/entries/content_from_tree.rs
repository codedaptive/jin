use ccvcslib::RevisionEntry;

use super::{path_string, EntriesError};
use crate::EntryContent;

/// What a tree entry holds, by git's mode: `100644` a file, `100755` an executable file, `120000` a link whose blob
/// is its target, `160000` a submodule at the entry's commit with nothing uncommitted (a tree holds only commits).
/// A file or link without its `blob`, or any other mode, is `BadOutput`.
pub(crate) fn content_from_tree(entry: &RevisionEntry, blob: Option<Vec<u8>>) -> Result<EntryContent, EntriesError> {
    let missing = || EntriesError::BadOutput(format!("no blob read for {}", entry.path));
    match entry.mode.as_str() {
        "100644" => Ok(EntryContent::File { executable: false, bytes: blob.ok_or_else(missing)? }),
        "100755" => Ok(EntryContent::File { executable: true, bytes: blob.ok_or_else(missing)? }),
        "120000" => Ok(EntryContent::Link { target: path_string(&blob.ok_or_else(missing)?)? }),
        "160000" => Ok(EntryContent::Submodule { commit: entry.id.clone(), uncommitted: Vec::new() }),
        mode => Err(EntriesError::BadOutput(format!("mode {mode} of {}", entry.path))),
    }
}
