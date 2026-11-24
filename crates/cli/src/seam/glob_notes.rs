//! glob_notes: the glob items of `covers` that match only paths in git's index that are not checked out.
use super::unmatched_globs::unmatched_globs;
use checks::{Check, CheckFile};

/// One entry per check, in check order: for each glob item of its `covers` list that covers none of `paths` (the
/// paths on disk) but some path of `not_checked_out` (the paths in git's index that are not checked out:
/// skip-worktree or missing, so outside a sparse cone or deleted), outside the folders no check ever covers, the note
/// `{file}:{line}:{col}  covers "{item}" matches no checked-out file`, placed as `glob_problems` places a problem. A
/// glob matching neither is `glob_problems`' and gets no note.
pub(crate) fn glob_notes(
    checks: &[Check],
    files: &[CheckFile],
    paths: &[String],
    not_checked_out: &[String],
) -> Vec<Vec<String>> {
    checks
        .iter()
        .map(|check| {
            let unmatched_not_checked_out = unmatched_globs(check, files, not_checked_out);
            unmatched_globs(check, files, paths)
                .into_iter()
                .filter(|glob| !unmatched_not_checked_out.contains(glob))
                .map(|(item, line, col)| {
                    format!("{}:{line}:{col}  covers \"{item}\" matches no checked-out file", check.file)
                })
                .collect()
        })
        .collect()
}
