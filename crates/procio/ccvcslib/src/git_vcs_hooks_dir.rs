//! `GitVcs::hooks_dir`: where a git working copy's hooks live (off the `Vcs` trait: only git has hooks).

use super::git_run::git_run;
use super::reply_line::reply_line;
use super::{GitVcs, VcsError};
use std::path::{Path, PathBuf};

impl GitVcs {
    /// `git rev-parse --git-path hooks` in `dir`, trimmed, which honours `core.hooksPath` and a linked worktree's
    /// shared hooks folder; git prints it relative to `dir` unless it is absolute, so it is joined onto `dir`. An
    /// empty answer is Failed. The fork's `gitHooksDir` (4fdda779 src/sync/git-hooks.ts:75).
    pub fn hooks_dir(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        reply_line(git_run(dir, &["rev-parse", "--git-path", "hooks"], self.policy)).map(|line| dir.join(line))
    }
}
