use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

use checks::{EntryKind, FolderEntry, RepoReader};

use ccvcslib::{GitVcs, RevisionEntry, RevisionEntryKind, Vcs};

use crate::entries::EntriesError;

/// A `checks::RepoReader` over one commit's tree, as `files_at_revision` listed it (gitlinks included). It holds the
/// tree's listing (ids, paths and kinds) and none of the tree's contents: a file is read from `repo`'s object store by
/// its blob id only when `read_file` asks for it. Folders are worked out from the tree's paths, so a gitlink is a
/// `Folder` that lists as empty, the same as a submodule on disk. Each blob is asked of git once per reader: the bytes
/// read are kept by blob id and a later read of the same blob is answered from there, so the cache holds only the blobs
/// read (in practice the manifests a package cover reads). It is not `Sync`: the cache is a `RefCell`.
pub struct CommitReader {
    /// The repository whose object store holds the tree's blobs.
    pub(super) repo: PathBuf,
    /// Every file, link and gitlink of the commit's tree.
    pub(super) tree: Vec<RevisionEntry>,
    /// The bytes of each blob read so far, by blob id.
    pub(super) read: RefCell<BTreeMap<String, Vec<u8>>>,
}

impl RepoReader for CommitReader {
    /// The blob of the tree entry at `path`: from `read` when this reader has read that blob before, else read with
    /// one `stored_contents` question and kept. A link is refused before any read ("<path> is not a file"); a gitlink,
    /// or no entry at `path`, is no file.
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        let entry = self.tree.iter().find(|entry| entry.path == path && kind_of(entry) != EntryKind::Folder);
        let Some(entry) = entry else {
            return Err(format!("no file at {path} in the commit"));
        };
        if entry.kind() == RevisionEntryKind::Link {
            return Err(format!("{path} is not a file"));
        }
        if let Some(bytes) = self.read.borrow().get(&entry.id) {
            return Ok(bytes.clone());
        }
        let bytes = GitVcs::default()
            .stored_contents(&self.repo, std::slice::from_ref(&entry.id))
            .map_err(|error| EntriesError::from(error).to_string())?
            .pop()
            .ok_or_else(|| format!("git printed no object for {path}"))?;
        self.read.borrow_mut().insert(entry.id.clone(), bytes.clone());
        Ok(bytes)
    }

    /// The entries directly in `folder`, in the tree's order, each name once: an entry directly in it takes its kind
    /// from `kind_of`, and a deeper path makes its first folder a `Folder`.
    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        let prefix = if folder == "." { String::new() } else { format!("{folder}/") };
        let mut listed: Vec<FolderEntry> = Vec::new();
        for entry in &self.tree {
            let Some(rest) = entry.path.strip_prefix(&prefix) else {
                continue;
            };
            let (name, kind) = match rest.split_once('/') {
                Some((first, _)) => (first, EntryKind::Folder),
                None => (rest, kind_of(entry)),
            };
            if !listed.iter().any(|seen| seen.name == name) {
                listed.push(FolderEntry { name: name.to_owned(), kind });
            }
        }
        Ok(listed)
    }
}

/// The kind `entry` lists as: a link is a `Link`, a gitlink (a submodule's commit, which has no blob to read) is a
/// `Folder`, a folder is a `Folder`, and a file, executable or not, is a `File`.
fn kind_of(entry: &RevisionEntry) -> EntryKind {
    match entry.kind() {
        RevisionEntryKind::Link => EntryKind::Link,
        RevisionEntryKind::NestedRepository | RevisionEntryKind::Folder => EntryKind::Folder,
        RevisionEntryKind::File | RevisionEntryKind::ExecutableFile => EntryKind::File,
    }
}
