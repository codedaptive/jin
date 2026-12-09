//! `own_edits`: the paths that differ from the commit which are the folder's own edits.

use super::absence::Absence;

/// The folder's own edits (spec s7, s8): the `dirty` paths, in their order, less each one `absent` lists as `LeftOut`
/// (a path the folder's sparse patterns leave out is not an edit for being absent or edited on disk); then each
/// `hidden` path not already listed: an edit git status cannot tell apart or does not look at, such as a staged change
/// to a left-out path, which counts even though `absent` lists the path as `LeftOut`, a bit-only deletion, or a
/// `Deleted` path whose file is on disk. A path `absent` lists as `Deleted` counts only through `dirty` or `hidden`: a
/// declared submodule whose folder is absent can be listed `Deleted` while git status shows nothing for it, and it
/// is not an edit.
pub(crate) fn own_edits(dirty: &[String], absent: &[(String, Absence)], hidden: &[String]) -> Vec<String> {
    let mut edits: Vec<String> = dirty
        .iter()
        .filter(|path| !absent.iter().any(|(left, absence)| left == *path && *absence == Absence::LeftOut))
        .cloned()
        .collect();
    for path in hidden {
        if !edits.contains(path) {
            edits.push(path.clone());
        }
    }
    edits
}
