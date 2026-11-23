//! `index_files`: every path in the git index, and where each one's file stands in the work tree.
//!
//! No sibling unit tests: it starts git, which a unit test may not. Its parse (`parse_index_entries`) has its own; it
//! is proved by the integration test in `tests/index_files.rs`.

use std::ffi::OsString;
use std::path::Path;

use crate::index_entry::IndexEntry;
use crate::parse_index_entries::parse_index_entries;
use crate::{git_cmd, run, GitError};

/// The whole index of the repository containing `repo`, whatever directory of it `repo` is: every path in git's
/// order, each listed once and relative to the top of the repository, with its state in the work tree (checked out,
/// skip-worktree or missing).
///
/// `tracked_files` leaves out deleted files, which are absent from the work tree, and skip-worktree entries, whose
/// presence git does not check. This is the whole index, for a question such as whether a path pattern matches any
/// tracked path at all, which a sparse checkout must not change. `ls-files` is local: it reaches no network.
///
/// Errors: `GitError::Run` when git could not run, `GitError::Exit` when it did not exit with code 0 (a signal
/// included), and `GitError::BadOutput` when its output has an entry the parse cannot read.
pub fn index_files(repo: &Path) -> Result<Vec<IndexEntry>, GitError> {
    // `-z` keeps each path's bytes exactly, with no quoting of unusual names. `-t` tags each entry with its status,
    // so a skip-worktree (`S`) entry can be told from a cached (`H`) one. `--cached` lists every index entry;
    // `--deleted` adds an `R` entry for each one missing from the work tree. `--full-name` makes each path relative
    // to the top of the repository. `--` ends the options, and the `:/` pathspec (top magic, honoured because
    // `git_cmd` clears `GIT_LITERAL_PATHSPECS`) widens the listing from `repo`'s directory to the whole repository.
    let cmd = git_cmd(
        repo,
        ["ls-files", "-z", "-t", "--cached", "--deleted", "--full-name", "--", ":/"]
            .into_iter()
            .map(OsString::from)
            .collect(),
    );
    let out = run(&cmd)?;
    if out.code != Some(0) {
        return Err(GitError::Exit { args: cmd.args.clone(), code: out.code, stderr: out.stderr });
    }
    parse_index_entries(&out.stdout).ok_or_else(|| GitError::BadOutput { args: cmd.args.clone(), stdout: out.stdout })
}
