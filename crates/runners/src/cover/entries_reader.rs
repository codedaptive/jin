//! `EntriesReader`: the cover entries of a folder read as a repository.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use super::file_bytes::file_bytes;
use super::folder_listing::folder_listing;
use checks::{EntryKind, FolderEntry, RepoReader};
use receipts::{CoverEntry, EntryContent};

/// git's id for the empty blob in a SHA-1 repository: an empty file's entry holding only this id is read as empty
/// bytes, with no repository folder needed.
const EMPTY_BLOB_SHA1: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
/// git's id for the empty blob in a SHA-256 repository.
const EMPTY_BLOB_SHA256: &str = "473a0f4c3be8a93681a267e3b1e9a7dcda1185436fe141f7749120a303721813";

/// A `checks::RepoReader` over `receipts::CoverEntry`s, as `read_folder` lists them. `read_file` finds a path's entry
/// through a map from path to entry, built on the first `read_file` and kept for the reader's life (the first entry at
/// a path wins), and gives a `File` entry's bytes: the bytes it holds, or, for an entry that holds only its git id
/// (empty bytes), the bytes `file_bytes` reads under the reader's repository top (from disk, or from git's object
/// store for a path the folder leaves out); a reader made by `new` has no top, so such an entry is an error. An entry
/// that holds only git's empty-blob id is empty bytes, with or without a top. A link or submodule
/// at the path is the error "<path> is not a file", and no entry at it is "no file at <path>". `list_folder` is
/// `folder_listing` over the entries' paths: an entry directly in the folder lists by its own kind (a submodule as a
/// `Folder`), and a submodule, having no entries under it, lists as empty.
pub struct EntriesReader<'a> {
    entries: &'a [CoverEntry],
    root: Option<&'a Path>,
    /// Built lazily: `covered_hash_in` makes a reader for every check, and only a package cover reads a file.
    by_path: OnceLock<HashMap<&'a str, &'a EntryContent>>,
}

impl<'a> EntriesReader<'a> {
    /// A reader over `entries`, whose paths are repository-relative with `/`, that reads only the bytes they hold.
    pub fn new(entries: &'a [CoverEntry]) -> Self {
        Self { entries, root: None, by_path: OnceLock::new() }
    }

    /// A reader over `entries` of the folder read at `repo_root`, the repository's top, that reads a file's bytes
    /// under it when its entry holds only its id.
    pub fn at(repo_root: &'a Path, entries: &'a [CoverEntry]) -> Self {
        Self { entries, root: Some(repo_root), by_path: OnceLock::new() }
    }
}

impl RepoReader for EntriesReader<'_> {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        let by_path = self.by_path.get_or_init(|| {
            let mut map = HashMap::with_capacity(self.entries.len());
            for entry in self.entries {
                map.entry(entry.path.as_str()).or_insert(&entry.content);
            }
            map
        });
        match by_path.get(path).copied() {
            Some(EntryContent::File { bytes, id: Some(id), .. })
                if bytes.is_empty() && [EMPTY_BLOB_SHA1, EMPTY_BLOB_SHA256].contains(&id.as_str()) =>
            {
                Ok(Vec::new())
            }
            Some(EntryContent::File { bytes, id: Some(id), .. }) if bytes.is_empty() => match self.root {
                Some(root) => file_bytes(root, path, id),
                None => Err("the folder read holds only its git id, and this reader has no repository folder to read it \
                             from"
                    .into()),
            },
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
