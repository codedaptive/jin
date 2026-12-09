//! `outside_state`: the state of each input a check reads from outside the repository (spec s8).
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::io::ErrorKind;
use std::path::Path;

use receipts::{bytes_digest, CoverEntry};

use super::checkout_state::checkout_state;
use super::disk_executable::disk_executable;
use super::file_content::file_content;
use super::folder_kind::folder_kind;
use super::folder_kind_type::FolderKind;
use super::input_state::InputState;
use super::is_jj_path::is_jj_path;
use super::jj_workspace_entries::jj_workspace_entries;
use super::outside_state_type::OutsideState;
use super::tree_digest::tree_digest;
use super::walk_folder::walk_folder;

/// One state per entry of `check.outside`, in its order, each entry resolved against `repo_root` and read with
/// links followed. Nothing there (a dangling link included) is `Absent`; an entry whose last name is `.jj`, of any type
/// (a file, a link or a folder), is the digest of no entries, never read; any other file is its content and exec bit;
/// any other folder counts by its `folder_kind`: a folder that is the top of its own repository is its commit and
/// changes; a git store (a bare repository, a jj workspace's store) is its `HEAD` commit with no changes, its contents
/// never hashed; a jj workspace with no `.git` is the digest of the entries its `.gitignore` files do not ignore, plus
/// every file `@` holds, as `jj_workspace_entries` gives them; any other folder is the digest of the entries
/// `walk_folder` gives. In either digest a `.jj` entry of any type is never read, and a checkout or git store inside
/// counts by its commit (a checkout with its changes too), never by its files. Any other failure to read is an error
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

/// The state of the declared `entry` at `full`. A `.jj` entry that is not a folder skips the file branch and reaches
/// `folder_kind`, which names it a `JjFolder` from its last name alone, reading nothing.
fn input_state(entry: &str, full: &Path) -> Result<InputState, String> {
    let meta = match std::fs::metadata(full) {
        Ok(meta) => meta,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(InputState::Absent),
        Err(err) => return Err(err.to_string()),
    };
    if !meta.is_dir() && !is_jj_path(full) {
        let bytes = || std::fs::read(full).map_err(|err| err.to_string());
        let content = file_content(bytes, disk_executable(&meta), None, None)?;
        return Ok(InputState::File { digest: bytes_digest(&CoverEntry { path: entry.to_owned(), content }) });
    }
    Ok(match folder_kind(full)? {
        FolderKind::JjFolder => InputState::Folder { digest: tree_digest(&[]) },
        FolderKind::JjWorkspace => InputState::Folder { digest: tree_digest(&jj_workspace_entries(full)?) },
        FolderKind::Store { commit } => checkout_state(commit, &[]),
        FolderKind::Checkout { commit, changes } => checkout_state(commit, &changes),
        FolderKind::Plain => InputState::Folder { digest: tree_digest(&walk_folder(full)?) },
    })
}
