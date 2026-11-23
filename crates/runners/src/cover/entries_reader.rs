//! `EntriesReader`: the cover entries of a folder read as a repository.

use super::folder_listing::folder_listing;
use checks::{EntryKind, FolderEntry, RepoReader};
use receipts::{CoverEntry, EntryContent};

/// A `checks::RepoReader` over `receipts::CoverEntry`s, as `read_covered_code` lists them. `read_file` gives a
/// `File` entry's bytes; a link or submodule at the path is the error "<path> is not a file", and no entry at it is
/// "no file at <path>". `list_folder` is `folder_listing` over the entries' paths: an entry directly in the folder
/// lists by its own kind (a submodule as a `Folder`), and a submodule, having no entries under it, lists as empty.
pub struct EntriesReader<'a> {
    entries: &'a [CoverEntry],
}

impl<'a> EntriesReader<'a> {
    /// A reader over `entries`, whose paths are repository-relative with `/`.
    pub fn new(entries: &'a [CoverEntry]) -> Self {
        Self { entries }
    }
}

impl RepoReader for EntriesReader<'_> {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        match self.entries.iter().find(|entry| entry.path == path).map(|entry| &entry.content) {
            Some(EntryContent::File { bytes, .. }) => Ok(bytes.clone()),
            Some(EntryContent::Link { .. } | EntryContent::Submodule { .. }) => Err(format!("{path} is not a file")),
            None => Err(format!("no file at {path}")),
        }
    }

    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        folder_listing(self.entries.iter().map(|e| (e.path.as_str(), &e.content)), folder, &|content| {
            Ok(own_kind(content))
        })
    }
}

fn own_kind(content: &EntryContent) -> EntryKind {
    match content {
        EntryContent::File { .. } => EntryKind::File,
        EntryContent::Link { .. } => EntryKind::Link,
        EntryContent::Submodule { .. } => EntryKind::Folder,
    }
}
