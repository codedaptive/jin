//! git_build_inputs: what git says about the build's repository, for `build_id_at`. Shared with `build.rs` through
//! `#[path]`; it reaches `files_bytes` as its sibling (`super::`), declared beside it in both.
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::files_bytes;

/// The full commit `HEAD` names in the repository whose top is `root`, and what differs from it: the
/// `git diff HEAD` output, then the untracked files under `crates/` (`files_bytes`); empty when clean. `(None, [])`
/// when `root` is not the top of a git work tree (a folder inside another repository included), `HEAD` names no
/// commit, or git fails. The top and HEAD are asked through ccvcslib, the diff and the untracked files through
/// procio; nothing here fails.
pub fn git_build_inputs(root: &Path) -> (Option<String>, Vec<u8>) {
    match head(root).and_then(|head| changes(root).map(|changes| (head, changes))) {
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

/// `--no-ext-diff` so a configured diff tool cannot change the bytes; `--binary` so a binary change counts.
fn changes(root: &Path) -> Option<Vec<u8>> {
    // Through procio, the diff and the untracked list alike: ccvcslib has no question that gives these bytes (its
    // uncommitted diff pins other flags, and its untracked listing decodes a name that is not UTF-8 lossily).
    let args = ["diff", "--no-ext-diff", "--binary", "HEAD"].map(OsString::from).to_vec();
    let diff = procio::run(&procio::git_cmd(root, args)).ok().filter(|out| out.code == Some(0))?;
    let mut untracked = procio::untracked_files(root).ok()?;
    untracked.retain(|path| path.starts_with("crates"));
    let mut bytes = diff.stdout;
    bytes.extend(files_bytes(root, untracked));
    Some(bytes)
}
