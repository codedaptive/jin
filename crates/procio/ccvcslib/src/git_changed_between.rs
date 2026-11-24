//! `git_changed_between`: the paths that differ between two commits.

use super::git_run::git_run;
use super::is_revision_id::is_revision_id;
use super::parse_name_status::parse_name_status;
use super::reply_text::reply_text;
use super::{ChangedPath, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git diff --name-status -z --no-renames <from> <to> --` in `dir`, read by `parse_name_status`: paths relative to
/// the working copy's root. Both revisions must be object ids (`is_revision_id`), checked before git runs, as
/// `git_revision_distance` does, so neither can reach git as an option or a revision expression. Asked by the
/// overlay's `overlay_changes` (crates/index/src/overlay/overlay_changes.rs); R-24.5 names the question.
pub(crate) fn git_changed_between(
    policy: GitEnvPolicy,
    dir: &Path,
    from: &Revision,
    to: &Revision,
) -> Result<Vec<ChangedPath>, VcsError> {
    if !is_revision_id(&from.0) || !is_revision_id(&to.0) {
        return Err(VcsError::Failed("not a revision id".to_string()));
    }
    let args = ["diff", "--name-status", "-z", "--no-renames", &from.0, &to.0, "--"];
    reply_text(git_run(dir, &args, policy)).map(|output| parse_name_status(&output))
}
