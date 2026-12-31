//! Every file of a worktree with its state, and the code hash of a part of it.
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileStates(pub BTreeMap<String, String>);

impl FileStates {
    /// The state of `path`, `-` when the worktree has no such file.
    pub fn file(&self, path: &str) -> &str {
        self.0.get(path).map_or("-", String::as_str)
    }

    pub fn code_hash(&self, paths: &[String]) -> String {
        let mut hasher = Sha256::new();
        let mut prefix = "";
        let present = |state: &&String| state.as_str() != "-";
        for (path, state) in self.0.iter().filter(|(path, state)| present(state) && paths.iter().any(|p| inside(path, p))) {
            if state.starts_with(cjin_rows::UNREADABLE) {
                prefix = cjin_rows::UNREADABLE;
            }
            for field in [path, state] {
                hasher.update(field.as_bytes());
                hasher.update([0u8]);
            }
        }
        hasher.finalize().iter().fold(prefix.to_string(), |hash, b| format!("{hash}{b:02x}"))
    }
}

fn inside(path: &str, folder: &str) -> bool {
    let folder = folder.trim_end_matches('/');
    folder.is_empty() || path == folder || path.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}

#[cfg(test)]
#[path = "file_states_tests.rs"]
mod file_states_tests;
