//! `EntriesReader`: the cover entries of a folder read as a repository.

use checks::{EntryKind, FolderEntry, RepoReader};
use receipts::{CoverEntry, EntryContent};

/// The entries `read_covered_code` built for a folder, read through `checks::RepoReader`. A folder's listing is
/// worked out from the entries' paths: an entry directly in it lists by its own kind (a submodule as a `Folder`),
/// and a deeper one makes its first path component a `Folder`. A submodule has no entries under it, so it lists
/// as empty.
pub(crate) struct EntriesReader<'a> {
    entries: &'a [CoverEntry],
}

impl<'a> EntriesReader<'a> {
    /// A reader over `entries`, whose paths are repository-relative with `/`.
    pub(crate) fn new(entries: &'a [CoverEntry]) -> Self {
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
        let prefix = if folder == "." { String::new() } else { format!("{folder}/") };
        let mut listed: Vec<FolderEntry> = Vec::new();
        for entry in self.entries {
            let Some(rest) = entry.path.strip_prefix(&prefix) else {
                continue;
            };
            let (name, kind) = match rest.split_once('/') {
                Some((first, _)) => (first, EntryKind::Folder),
                None => (rest, own_kind(&entry.content)),
            };
            if !listed.iter().any(|listed| listed.name == name) {
                listed.push(FolderEntry { name: name.to_owned(), kind });
            }
        }
        Ok(listed)
    }
}

fn own_kind(content: &EntryContent) -> EntryKind {
    match content {
        EntryContent::File { .. } => EntryKind::File,
        EntryContent::Link { .. } => EntryKind::Link,
        EntryContent::Submodule { .. } => EntryKind::Folder,
    }
}
