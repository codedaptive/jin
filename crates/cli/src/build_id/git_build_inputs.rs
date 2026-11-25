//! git_build_inputs: what git says about the build's repository, for `build_id_at`. Shared with `build.rs` through
//! `#[path]`; it reaches `files_bytes` as its sibling (`super::`), declared beside it in both.
use std::fs;
use std::path::Path;

use ccvcslib::{GitVcs, Revision, Vcs};

use super::files_bytes;

/// The full commit `HEAD` names in the repository whose top is `root`, and what differs from it: the working tree's
/// diff against that commit, then the untracked files under `crates/` (`files_bytes`); empty when clean. `(None, [])`
/// when `root` is not the top of a git work tree (a folder inside another repository included), `HEAD` names no
/// commit, or git fails. The top, HEAD, the diff and the untracked files are all asked through ccvcslib; nothing
/// here fails.
pub fn git_build_inputs(root: &Path) -> (Option<String>, Vec<u8>) {
    match head(root).and_then(|head| changes(root, &head).map(|changes| (head, changes))) {
        Some((head, changes)) => (Some(head), changes),
        None => (None, Vec::new()),
    }
}

fn head(root: &Path) -> Option<String> {
    let top = GitVcs::default().working_copy_root(root).ok()?;
    if fs::canonicalize(top).ok()? != fs::canonicalize(root).ok()? {
        return None;
    }
    GitVcs::default().revision(root).ok().map(|revision| revision.0)
}

/// The diff's bytes, then the untracked files under `crates/` as `files_bytes` gives them.
fn changes(root: &Path, head: &str) -> Option<Vec<u8>> {
    // working_tree_diff runs `git diff --no-ext-diff --binary <head> --`, whose bytes are those of
    // `git diff --no-ext-diff --binary HEAD` (config injected through the environment, GIT_CONFIG and its kin,
    // excepted: ccvcslib removes it): a configured diff tool cannot change them and a binary change counts.
    // untracked_entries keeps each name's bytes as git printed them, so on unix a file whose name is not UTF-8 is still
    // read (`files_bytes` writes its name lossily); off unix the listing fails there, so `changes` is None.
    let mut bytes = GitVcs::default().working_tree_diff(root, &Revision(head.to_string())).ok()?;
    let mut untracked = GitVcs::default().untracked_entries(root).ok()?;
    untracked.retain(|path| path.starts_with("crates"));
    bytes.extend(files_bytes(root, untracked));
    Some(bytes)
}
