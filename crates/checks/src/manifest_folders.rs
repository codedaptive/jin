//! `manifest_folders`: every folder of the repository that holds a `Cargo.toml`.

use crate::folder_file::folder_file;
use crate::manifest_file::MANIFEST_FILE;
use crate::{EntryKind, RepoReader};

/// The repository-relative folders (`.` is the top), sorted, whose listing has an entry named `Cargo.toml` of any
/// kind, found by listing every folder from the top down. A link or submodule named `Cargo.toml` is counted, so the
/// caller can report it unreadable; a submodule lists as empty, so nothing inside one is found.
pub(crate) fn manifest_folders(reader: &dyn RepoReader) -> Result<Vec<String>, String> {
    let mut waiting = vec![".".to_owned()];
    let mut found = Vec::new();
    while let Some(folder) = waiting.pop() {
        for entry in reader.list_folder(&folder)? {
            if entry.name == MANIFEST_FILE {
                found.push(folder.clone());
            }
            if entry.kind == EntryKind::Folder {
                waiting.push(folder_file(&folder, &entry.name));
            }
        }
    }
    found.sort();
    Ok(found)
}

#[cfg(test)]
#[path = "manifest_folders_tests.rs"]
mod manifest_folders_tests;
