//! `outside_state`: the state of each input a check reads from outside the repository (spec s8).
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::io::ErrorKind;
use std::path::Path;

use receipts::{bytes_digest, CoverEntry};

use super::checkout_state::checkout_state;
use super::disk_executable::disk_executable;
use super::file_content::file_content;
use super::input_state::InputState;
use super::is_jj_workspace::is_jj_workspace;
use super::jj_workspace_entries::jj_workspace_entries;
use super::nested_repository::nested_repository;
use super::outside_state_type::OutsideState;
use super::own_top::own_top;
use super::store_commit::store_commit;
use super::tree_digest::tree_digest;
use super::walk_folder::walk_folder;

/// One state per entry of `check.outside`, in its order, each entry resolved against `repo_root` and read with
/// links followed. Nothing there (a dangling link included) is `Absent`; a file is its content and exec bit; a
/// folder that is the top of its own repository is its commit and changes; a folder that is a git store (a bare
/// repository, a jj workspace's store, as `store_commit` judges it) is its `HEAD` commit with no changes, its contents
/// never hashed; a jj workspace with no `.git` (`is_jj_workspace`) is the digest of the entries outside any `.jj`
/// folder that its `.gitignore` files do not ignore, plus every file `@` holds, as `jj_workspace_entries` gives them,
/// read with no git; any other folder is the digest of every entry under it. Any other failure to read is an error
/// naming the declared entry. It writes nothing.
pub fn outside_state(check: &checks::Check, repo_root: &Path) -> Result<Vec<OutsideState>, String> {
    check
        .outside
        .iter()
        .map(|entry| {
            let state =
                input_state(entry, &repo_root.join(entry)).map_err(|err| format!("could not read {entry}: {err}"))?;
            Ok(OutsideState { entry: entry.clone(), state })
        })
        .collect()
}

/// The state of the declared `entry` at `full`.
fn input_state(entry: &str, full: &Path) -> Result<InputState, String> {
    let meta = match std::fs::metadata(full) {
        Ok(meta) => meta,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(InputState::Absent),
        Err(err) => return Err(err.to_string()),
    };
    if !meta.is_dir() {
        let bytes = || std::fs::read(full).map_err(|err| err.to_string());
        let content = file_content(bytes, disk_executable(&meta), None, None)?;
        return Ok(InputState::File { digest: bytes_digest(&CoverEntry { path: entry.to_owned(), content }) });
    }
    if is_jj_workspace(full) {
        return Ok(InputState::Folder { digest: tree_digest(&jj_workspace_entries(full)?) });
    }
    if let Some(commit) = store_commit(full)? {
        return Ok(checkout_state(commit, &[]));
    }
    if own_top(full)? {
        let (commit, changes) = nested_repository(full)?;
        return Ok(checkout_state(commit, &changes));
    }
    Ok(InputState::Folder { digest: tree_digest(&walk_folder(full)?) })
}
