//! `EntriesReader`: the cover entries of a folder read as a repository.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::OnceLock;

use super::file_bytes::file_bytes;
use super::folder_listing::folder_listing;
use super::left_out_paths::left_out_paths;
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
/// (empty bytes), the bytes `file_bytes` reads under the reader's repository top: a path the folder's sparse patterns
/// leave out from git's object store by its id, as the index (git) or `@` (jj) holds it, never from disk; any other
/// path from disk, or from the store when it is not on disk. A reader made by `new` has no top, so such an entry is
/// an error. An entry that holds only git's empty-blob id is empty bytes, with or without a top. A link or submodule
/// at the path is the error "<path> is not a file", and no entry at it is "no file at <path>". `list_folder` is
/// `folder_listing` over the entries' paths: an entry directly in the folder lists by its own kind (a submodule as a
/// `Folder`), and a submodule, having no entries under it, lists as empty.
pub struct EntriesReader<'a> {
    pub(super) entries: &'a [CoverEntry],
    pub(super) root: Option<&'a Path>,
    /// Built lazily: `covered_hash_in` makes a reader for every check, and only a package cover reads a file.
    pub(super) by_path: OnceLock<HashMap<&'a str, &'a EntryContent>>,
    /// The left-out paths: the read's own for `of` (entries_reader_of.rs); for `at`, `left_out_paths` of the top,
    /// worked out once, on the first entry read that holds an id other than git's empty-blob id, so a reader that
    /// reads none starts no git.
    pub(super) left_out: OnceLock<Result<Cow<'a, BTreeSet<String>>, String>>,
}

impl<'a> EntriesReader<'a> {
    /// A reader over `entries`, whose paths are repository-relative with `/`, that reads only the bytes they hold.
    pub fn new(entries: &'a [CoverEntry]) -> Self {
        Self { entries, root: None, by_path: OnceLock::new(), left_out: OnceLock::new() }
    }

    /// A reader over `entries` of the folder read at `repo_root`, the repository's top, that reads a file's bytes
    /// under it when its entry holds only its id. Which paths are left out is asked of the folder (`left_out_paths`)
    /// once, when the first entry is read that holds an id other than git's empty-blob id (an empty-blob entry is
    /// empty bytes, with no lookup); an error there is that read's error. The entries do not carry the
    /// set their read used, so this lookup is a second one, taken later.
    pub fn at(repo_root: &'a Path, entries: &'a [CoverEntry]) -> Self {
        Self { entries, root: Some(repo_root), by_path: OnceLock::new(), left_out: OnceLock::new() }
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
                Some(root) => {
                    let left_out = self
                        .left_out
                        .get_or_init(|| left_out_paths(root).map(Cow::Owned))
                        .as_ref()
                        .map_err(|err| format!("could not tell whether {path} is left out of the folder: {err}"))?;
                    file_bytes(root, path, id, left_out.contains(path))
                }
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
