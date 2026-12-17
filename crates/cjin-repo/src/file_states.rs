//! Every file of a worktree with its state, and the code hash of a part of it.
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// Every file git sees in a worktree (tracked, and new files not ignored), by `/`-separated path, each with its state:
/// the git blob id of what the file holds, followed by `+x` for an executable file, `@` for a link or `/` for a
/// nested repository. A tracked file holds its index entry's id unless the worktree changed it, in which case it
/// holds the id of the worktree's bytes. A file a sparse checkout leaves out holds its index entry's id, never
/// absent. A tracked file deleted from the worktree is `-`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileStates(pub BTreeMap<String, String>);

impl FileStates {
    /// The state of `path`, `-` when the worktree has no such file.
    pub fn file(&self, path: &str) -> &str {
        self.0.get(path).map_or("-", String::as_str)
    }

    /// The SHA-256, in hex, of the path and state of every file under `paths` (each a file or a folder, by whole
    /// path parts; the empty path is the whole worktree), in path order. Equal files give equal hashes; an edit,
    /// a new file or a deleted file under `paths` changes it. A file deleted from the worktree counts as no file, so
    /// the hash is the same before and after the deletion is committed.
    pub fn code_hash(&self, paths: &[String]) -> String {
        let mut hasher = Sha256::new();
        let present = |state: &&String| state.as_str() != "-";
        for (path, state) in self.0.iter().filter(|(path, state)| present(state) && paths.iter().any(|p| inside(path, p))) {
            for field in [path, state] {
                hasher.update(field.as_bytes());
                hasher.update([0u8]);
            }
        }
        hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }
}

fn inside(path: &str, folder: &str) -> bool {
    let folder = folder.trim_end_matches('/');
    folder.is_empty() || path == folder || path.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}
