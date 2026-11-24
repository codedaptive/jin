//! `git_tracked_changes`: whether tracked content below a folder differs from the checked-out commit.

use super::git_run::git_run;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git diff --name-only -z --no-ext-diff --no-textconv HEAD -- .` in `dir`: true when it names any path, staged or
/// unstaged edits alike; untracked files are not compared. The fork's `workingTreeMatchesHead`, negated (4fdda779
/// src/extensions/queries/blast/diff.ts:202-205), with `core.quotePath=false` as the fork's runner sets it.
pub(crate) fn git_tracked_changes(policy: GitEnvPolicy, dir: &Path) -> Result<bool, VcsError> {
    let args = [
        "-c",
        "core.quotePath=false",
        "diff",
        "--name-only",
        "-z",
        "--no-ext-diff",
        "--no-textconv",
        "HEAD",
        "--",
        ".",
    ];
    Ok(!reply_text(git_run(dir, &args, policy))?.is_empty())
}
