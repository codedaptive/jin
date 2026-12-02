//! `wanted_entries`: which of a git folder's left-out paths `left_out_contents` reads from the index, each with its
//! object id.

use std::collections::BTreeMap;

use ccvcslib::RevisionEntryKind;

/// Each entry of `left_out` but a nested repository (it keys by its pin already), in order, with its index object id
/// from `ids`. With no such entry, `ids` is not called and the list is empty, so git is not run. An error from `ids`
/// comes back unchanged; a path `ids` holds no id for is the error "the index holds no entry for <path>".
pub(crate) fn wanted_entries(
    left_out: &[(String, RevisionEntryKind)],
    ids: impl FnOnce() -> Result<BTreeMap<String, String>, String>,
) -> Result<Vec<(String, RevisionEntryKind, String)>, String> {
    let files: Vec<&(String, RevisionEntryKind)> =
        left_out.iter().filter(|(_, kind)| *kind != RevisionEntryKind::NestedRepository).collect();
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let ids = ids()?;
    files
        .into_iter()
        .map(|(path, kind)| match ids.get(path) {
            Some(id) => Ok((path.clone(), *kind, id.clone())),
            None => Err(format!("the index holds no entry for {path}")),
        })
        .collect()
}
