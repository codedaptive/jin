//! `git_own_repository`: what a folder's own `.git` entry makes it.

use super::OwnRepository;
use super::gitdir_target::gitdir_target;
use std::fs;
use std::path::Path;

/// The fork's `classifyGitDir` (4fdda779 src/extraction/index.ts:903-924), from the file system alone. A `.git` folder
/// is `Embedded`. A `.git` pointer file is `OtherWorkingCopy` when its target points into some repository's
/// `.git/worktrees/<name>` or a submodule's `.git/modules/<module>/worktrees/<name>` (either separator), and
/// `Embedded` otherwise (a submodule checkout). A pointer that is not valid UTF-8 is decoded lossily, as the fork's
/// `readFileSync(…, 'utf8')` does (one U+FFFD per maximal invalid subpart), and parsed on; an unreadable file is
/// `Embedded`. `None` when `.git` is missing or neither a folder nor a file. Symbolic links are followed.
pub(crate) fn git_own_repository(dir: &Path) -> OwnRepository {
    let git = dir.join(".git");
    let Ok(metadata) = fs::metadata(&git) else {
        return OwnRepository::None;
    };
    if metadata.is_dir() {
        return OwnRepository::Embedded;
    }
    if !metadata.is_file() {
        return OwnRepository::None;
    }
    let text = fs::read(&git).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    match text.as_deref().and_then(gitdir_target) {
        Some(target) if points_into_worktrees(target) => OwnRepository::OtherWorkingCopy,
        _ => OwnRepository::Embedded,
    }
}

/// The fork's `(^|[\\/])\.git[\\/](modules[\\/][^\\/]+[\\/])?worktrees[\\/]`: a `.git` path segment followed by
/// `worktrees`, or by `modules`, one module name and `worktrees`.
fn points_into_worktrees(target: &str) -> bool {
    let segments: Vec<&str> = target.split(['/', '\\']).collect();
    // `worktrees` must be followed by a separator, so it is never the last segment.
    let before_last = segments.len().saturating_sub(1);
    (0..before_last).any(|i| {
        segments[i] == ".git"
            && (segments.get(i + 1) == Some(&"worktrees") && i + 1 < before_last
                || segments.get(i + 1) == Some(&"modules")
                    && segments.get(i + 2).is_some_and(|name| !name.is_empty())
                    && segments.get(i + 3) == Some(&"worktrees")
                    && i + 3 < before_last)
    })
}
