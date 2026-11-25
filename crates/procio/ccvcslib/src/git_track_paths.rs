//! `git_track_paths`: paths added to the index by their literal names, ignore rules overridden.

use super::git_limit::GitLimit;
use super::git_run_with_input::git_run_with_input;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// Ok without running git when `paths` is empty. Refuses, before git runs, a path containing NUL, since NUL
/// separates the paths git reads. Then `git -c core.autocrlf=false --literal-pathspecs add -f
/// --pathspec-from-file=- --pathspec-file-nul` in `dir`, given the paths (relative to `dir`) joined by NUL on stdin:
/// each names only itself (`[id].tsx`, `a*b`), and an ignored path is added too. A git failure is Failed with
/// git's words. It writes the index, so it runs with no time limit: it takes as long as the paths need. Answers
/// what Tensile's runners ask git when they add a sealed copy's files to its index.
pub(crate) fn git_track_paths(policy: GitEnvPolicy, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
    if paths.is_empty() {
        return Ok(());
    }
    if let Some(path) = paths.iter().find(|path| path.contains('\0')) {
        return Err(VcsError::Failed(format!("path contains NUL: {path:?}").into()));
    }
    let args = [
        "-c",
        "core.autocrlf=false",
        "--literal-pathspecs",
        "add",
        "-f",
        "--pathspec-from-file=-",
        "--pathspec-file-nul",
    ];
    let input = paths.join("\0");
    reply_bytes(git_run_with_input(dir, &args, policy, Some(input.as_bytes()), GitLimit::Unlimited)).map(drop)
}
