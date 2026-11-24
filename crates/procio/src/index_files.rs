//! `index_files`: every path in the git index, and where each one's file stands in the work tree.
//!
//! No sibling unit tests: it starts git, which a unit test may not. The listing and its parse are ccvcslib's
//! (`parse_tracked_entries` has its own tests); this mapping is proved by the integration test in
//! `tests/index_files.rs`.

use std::io;
use std::path::Path;

use ccvcslib::{GitVcs, TrackedEntry, Vcs, VcsError};

use crate::index_entry::IndexEntry;
use crate::work_tree_state::WorkTreeState;
use crate::{which, GitError, ProcError};

/// The whole index of the repository containing `repo`, whatever directory of it `repo` is: every path in git's
/// order, each listed once and relative to the top of the repository, with its state in the work tree (checked out,
/// skip-worktree or missing).
///
/// `tracked_files` leaves out deleted files, which are absent from the work tree, and skip-worktree entries, whose
/// presence git does not check. This is the whole index, for a question such as whether a path pattern matches any
/// tracked path at all, which a sparse checkout must not change. The listing is ccvcslib's
/// `GitVcs::default().tracked_entries` (`git ls-files` over the `:/` pathspec, local: it reaches no network); its
/// Lifecycle policy removes an inherited `GIT_LITERAL_PATHSPECS`, which would make git read `:/` as a file name.
/// ccvcslib bounds the listing: git is stopped after 10 s with no progress, or 60 s in all.
///
/// Errors:
/// - `GitError::Run(ProcError::NotFound { program: "git" })` when no `git` is on the path; asked first, since
///   ccvcslib's answer cannot tell a missing git from a stopped one.
/// - `GitError::NotARepository { repo }` when `repo` is not inside a git repository.
/// - `GitError::Run(ProcError::Spawn { program: "git", .. })` with the message "not started, or stopped before it
///   answered" when git could not be spawned, its output could not be read, or ccvcslib stopped it at its bound.
/// - `GitError::Run(ProcError::Spawn { program: "git", .. })` with ccvcslib's message when git ran and failed, or
///   printed a listing that cannot be read. Printed, it starts "git: could not run:" although git ran, and git's
///   exit code is not kept: ccvcslib's `VcsError::Failed` carries only the message.
pub fn index_files(repo: &Path) -> Result<Vec<IndexEntry>, GitError> {
    if which("git").is_none() {
        return Err(GitError::Run(ProcError::NotFound { program: "git".into() }));
    }
    match GitVcs::default().tracked_entries(repo) {
        Ok(entries) => Ok(entries.into_iter().map(index_entry).collect()),
        Err(VcsError::NotAWorkingCopy) => Err(GitError::NotARepository { repo: repo.to_path_buf() }),
        Err(VcsError::Unavailable) => Err(spawn_error(io::Error::other("not started, or stopped before it answered"))),
        Err(VcsError::Failed(msg)) => Err(spawn_error(io::Error::other(msg))),
    }
}

/// One ccvcslib entry as procio's: ccvcslib's LeftOut is git's skip-worktree.
fn index_entry(TrackedEntry { path, state }: TrackedEntry) -> IndexEntry {
    let state = match state {
        ccvcslib::WorkTreeState::CheckedOut => WorkTreeState::CheckedOut,
        ccvcslib::WorkTreeState::LeftOut => WorkTreeState::SkipWorktree,
        ccvcslib::WorkTreeState::Missing => WorkTreeState::Missing,
    };
    IndexEntry { path, state }
}

/// The error for a git that did not give a listing: a spawn error naming git, with `io` saying why.
fn spawn_error(io: io::Error) -> GitError {
    GitError::Run(ProcError::Spawn { program: "git".into(), io })
}
