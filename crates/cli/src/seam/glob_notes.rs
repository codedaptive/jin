//! glob_notes: the glob items of `covers` that match only paths in git's index that are not checked out.
use super::unmatched_globs::unmatched_globs;
use checks::{Check, CheckIndex};
use std::cell::OnceCell;

/// One entry per check, in check order: for each glob item of its `covers` list that covers none of `paths` (the
/// paths on disk) but some path of `not_checked_out` (the paths not checked out, `not_checked_out_paths`:
/// left out by the sparse patterns or deleted), outside the folders no check ever covers, the note
/// `{file}:{line}:{col}  covers "{item}" matches no checked-out file`, placed as `glob_problems` places a problem. A
/// glob matching neither is `glob_problems`' and gets no note.
/// `places` holds one cell of item positions per check, in check order, shared with `glob_problems` so each check's
/// file text is searched at most once.
pub(crate) fn glob_notes(
    checks: &[Check],
    places: &[OnceCell<Vec<(usize, usize)>>],
    index: &CheckIndex<'_>,
    paths: &[String],
    not_checked_out: &[String],
) -> Vec<Vec<String>> {
    checks
        .iter()
        .zip(places)
        .map(|(check, places)| {
            let unmatched_not_checked_out = unmatched_globs(check, places, index, not_checked_out);
            unmatched_globs(check, places, index, paths)
                .into_iter()
                .filter(|glob| !unmatched_not_checked_out.contains(glob))
                .map(|(item, line, col)| {
                    format!("{}:{line}:{col}  covers \"{item}\" matches no checked-out file", check.file)
                })
                .collect()
        })
        .collect()
}
