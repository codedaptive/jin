//! `own_edits`: the paths that differ from the commit which are the folder's own edits.

use super::absence::Absence;

/// The `dirty` paths, in their order, less each one `absent` lists as `LeftOut`: a path the folder's sparse patterns
/// leave out is not an edit (spec s8). A path `absent` lists as `Deleted` stays, since a deletion is the folder's own
/// edit.
pub(crate) fn own_edits(dirty: &[String], absent: &[(String, Absence)]) -> Vec<String> {
    dirty
        .iter()
        .filter(|path| !absent.iter().any(|(left, absence)| left == *path && *absence == Absence::LeftOut))
        .cloned()
        .collect()
}
