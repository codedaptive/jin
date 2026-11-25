//! `git_files`: the tracked, nested and untracked entries git lists for a folder.

use super::git_run::git_run;
use super::parse_staged_entries::parse_staged_entries;
use super::reply_text::reply_text;
use super::staged_listing::staged_listing;
use super::{GitEnvPolicy, VcsError, WorkingCopyFiles};
use std::path::Path;

/// The listings of the fork's `collectGitFiles` (4fdda779 src/extraction/index.ts:1404 and :1421): `staged_listing`
/// read by `parse_staged_entries` (gitlinks are `nested`, the rest `tracked`, except a skip-worktree entry whose file
/// is missing under `dir`, which is dropped, fork :1414: a sparse checkout lists files it left off disk, while
/// `update-index --skip-worktree` marks files that are still there), then `ls-files -z -o --exclude-standard` split
/// on NUL with empty entries dropped (`untracked`, names decoded lossily: a trailing `/` marks a folder git will not enter).
/// Either listing failing is the error.
pub(crate) fn git_files(policy: GitEnvPolicy, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
    let mut files = WorkingCopyFiles::default();
    for (path, is_gitlink, is_skip_worktree) in parse_staged_entries(&staged_listing(policy, dir)?) {
        if is_gitlink {
            files.nested.push(path);
        } else if !is_skip_worktree || dir.join(&path).exists() {
            files.tracked.push(path);
        }
    }
    let untracked = reply_text(git_run(dir, &["ls-files", "-z", "-o", "--exclude-standard"], policy))?;
    files.untracked = untracked.split('\0').filter(|rel| !rel.is_empty()).map(str::to_string).collect();
    Ok(files)
}
