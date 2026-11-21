//! `TestReader`: a repository held in memory, for tests.

use crate::{EntryKind, FolderEntry, RepoReader};

/// A repository as a list of entries, each a repository-relative path, its kind and its bytes. A folder's listing is
/// worked out from the paths: an entry directly in it is listed with its own kind, and a deeper one makes its first
/// folder a `Folder`. A `Folder` entry with nothing under it (a submodule) lists as empty. `read_file` fails, with
/// the message `refused`, for every path in `refused`.
pub(crate) struct TestReader {
    pub(crate) entries: Vec<(String, EntryKind, Vec<u8>)>,
    pub(crate) refused: Vec<&'static str>,
}

impl RepoReader for TestReader {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        if self.refused.contains(&path) {
            return Err("refused".to_owned());
        }
        let entry = self.entries.iter().find(|(entry, _, _)| entry == path);
        entry.map(|(_, _, bytes)| bytes.clone()).ok_or_else(|| format!("no file at {path}"))
    }

    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        let prefix = if folder == "." { String::new() } else { format!("{folder}/") };
        let mut listed: Vec<FolderEntry> = Vec::new();
        for (path, kind, _) in &self.entries {
            let Some(rest) = path.strip_prefix(&prefix) else {
                continue;
            };
            let (name, kind) = rest.split_once('/').map_or((rest, *kind), |(first, _)| (first, EntryKind::Folder));
            if !listed.iter().any(|entry| entry.name == name) {
                listed.push(FolderEntry { name: name.to_owned(), kind });
            }
        }
        Ok(listed)
    }
}
