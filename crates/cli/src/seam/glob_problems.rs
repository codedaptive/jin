//! glob_problems: the glob items of `covers` that match no path on disk nor in git's index.
use super::unmatched_globs::unmatched_globs;
use checks::{Check, CheckFile, Problem};
use std::cell::OnceCell;

/// One problem for each glob item of each check's `covers` list that covers none of `paths` (the paths on disk) and
/// none of `not_checked_out` (the paths in git's index that are not checked out: skip-worktree or missing), outside
/// the folders no check ever covers, in check order and then item order. A problem is placed at the item's opening
/// quote in `files`, or at the check's `id` when the items cannot be placed. Path items and the other covers give
/// none.
/// `places` holds one cell of item positions per check, in check order, shared with `glob_notes` so each check's file
/// text is searched at most once.
pub(crate) fn glob_problems(
    checks: &[Check],
    places: &[OnceCell<Vec<(usize, usize)>>],
    files: &[CheckFile],
    paths: &[String],
    not_checked_out: &[String],
) -> Vec<Problem> {
    checks
        .iter()
        .zip(places)
        .flat_map(|(check, places)| {
            let unmatched_not_checked_out = unmatched_globs(check, places, files, not_checked_out);
            unmatched_globs(check, places, files, paths)
                .into_iter()
                .filter(move |glob| unmatched_not_checked_out.contains(glob))
                .map(|(item, line, col)| Problem {
                    file: check.file.clone(),
                    line,
                    col,
                    what: format!("covers \"{item}\" matches no file"),
                    fix: "check the pattern".to_string(),
                })
        })
        .collect()
}
