use std::path::Path;

use checks::{EntryKind, FolderEntry, RepoReader};

use ccvcslib::{GitVcs, RevisionEntry, RevisionEntryKind, Vcs};

use crate::entries::EntriesError;

/// A `checks::RepoReader` over one commit's tree, as `files_at_revision` listed it (gitlinks included). Files are read
/// from `repo`'s object store by their blob ids; folders are worked out from the tree's paths, so a gitlink is a `Folder`
/// that lists as empty, the same as a submodule on disk.
pub(crate) struct CommitReader<'a> {
    /// The repository whose object store holds the tree's blobs.
    pub(crate) repo: &'a Path,
    /// Every file, link and gitlink of the commit's tree.
    pub(crate) tree: &'a [RevisionEntry],
}

impl RepoReader for CommitReader<'_> {
    /// The blob of the tree entry at `path`, read with one `stored_contents` question. A gitlink, or no entry at
    /// `path`, is no file.
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        let entry = self.tree.iter().find(|entry| entry.path == path && kind_of(entry) != EntryKind::Folder);
        let Some(entry) = entry else {
            return Err(format!("no file at {path} in the commit"));
        };
        let mut blobs = GitVcs::default()
            .stored_contents(self.repo, std::slice::from_ref(&entry.id))
            .map_err(|error| EntriesError::from(error).to_string())?;
        blobs.pop().ok_or_else(|| format!("git printed no object for {path}"))
    }

    /// The entries directly in `folder`, in the tree's order, each name once: an entry directly in it takes its kind
    /// from `kind_of`, and a deeper path makes its first folder a `Folder`.
    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        let prefix = if folder == "." { String::new() } else { format!("{folder}/") };
        let mut listed: Vec<FolderEntry> = Vec::new();
        for entry in self.tree {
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
/// `Folder`, and a file, executable or not, is a `File`.
fn kind_of(entry: &RevisionEntry) -> EntryKind {
    match entry.kind() {
        RevisionEntryKind::Link => EntryKind::Link,
        RevisionEntryKind::NestedRepository => EntryKind::Folder,
        RevisionEntryKind::File | RevisionEntryKind::ExecutableFile => EntryKind::File,
    }
}
