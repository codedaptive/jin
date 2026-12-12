use std::io::ErrorKind;
use std::path::Path;

use receipts::{bytes_digest, CoverEntry};

use super::checkout_state::checkout_state;
use super::disk_executable::disk_executable;
use super::file_content::file_content;
use super::folder_kind::folder_kind;
use super::folder_kind_type::FolderKind;
use super::input_state::InputState;
use super::is_jj_input::is_jj_input;
use super::jj_workspace_entries::jj_workspace_entries;
use super::tree_digest::tree_digest;
use super::walk_folder::walk_folder;

pub(crate) fn input_state_at(entry: &str, full: &Path, repo_root: &Path) -> Result<InputState, String> {
    let meta = match std::fs::metadata(full) {
        Ok(meta) => meta,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(InputState::Absent),
        Err(err) => return Err(err.to_string()),
    };
    if is_jj_input(full, repo_root)? {
        return Ok(InputState::Folder { digest: tree_digest(&[]) });
    }
    if !meta.is_dir() {
        let bytes = || std::fs::read(full).map_err(|err| err.to_string());
        let content = file_content(bytes, disk_executable(&meta), None, None)?;
        return Ok(InputState::File { digest: bytes_digest(&CoverEntry { path: entry.to_owned(), content }) });
    }
    Ok(match folder_kind(full)? {
        FolderKind::JjWorkspace => InputState::Folder { digest: tree_digest(&jj_workspace_entries(full)?) },
        FolderKind::Store { commit } => checkout_state(commit, &[]),
        FolderKind::Checkout { commit, changes } => checkout_state(commit, &changes),
        FolderKind::Plain => InputState::Folder { digest: tree_digest(&walk_folder(full)?) },
    })
}
