//! `wanted_entries`: which of a git folder's left-out paths `left_out_contents` reads from the index, each with its
//! object id.

use std::collections::BTreeMap;

use ccvcslib::RevisionEntryKind;

/// Each entry of `left_out` but a nested repository (`read_folder_typed` reads one at its pin
/// through `blob_contents`), in order, with its index object id from `ids`. A path `ids` holds no id for is the error
/// "the index holds no entry for <path>".
pub(crate) fn wanted_entries(
    left_out: &[(String, RevisionEntryKind)],
    ids: &BTreeMap<String, String>,
) -> Result<Vec<(String, RevisionEntryKind, String)>, String> {
    left_out
        .iter()
        .filter(|(_, kind)| *kind != RevisionEntryKind::NestedRepository)
        .map(|(path, kind)| match ids.get(path) {
            Some(id) => Ok((path.clone(), *kind, id.clone())),
            None => Err(format!("the index holds no entry for {path}")),
        })
        .collect()
}
