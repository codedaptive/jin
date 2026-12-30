mod is_folder;
mod list;
mod names_hash;
mod passed_over;
mod stored_list_digest;

pub use names_hash::names_hash;
pub use passed_over::passed_over;
pub use stored_list_digest::stored_list_digest;
use std::collections::{BTreeMap, BTreeSet};

/// Every path of a commit's tree and its state as `path_state` would give it in a worktree checked out there: a
/// blob's id (with `+x` when executable), `d` for a folder; and each folder's member names.
pub struct CommitTree {
    pub states: BTreeMap<String, String>,
    pub members: BTreeMap<String, BTreeSet<String>>,
}

impl CommitTree {
    pub fn from_paths<'a>(paths: impl Iterator<Item = &'a String>) -> CommitTree {
        let mut tree = CommitTree { states: BTreeMap::new(), members: BTreeMap::new() };
        tree.members.insert(cjin_rows::written_name("").to_string(), BTreeSet::new());
        for path in paths {
            let mut child = path.trim_end_matches('/');
            while let Some((parent, name)) = child.rsplit_once('/') {
                tree.members.entry(cjin_rows::written_name(parent).to_string()).or_default().insert(name.to_string());
                child = parent;
            }
            tree.members.entry(cjin_rows::written_name("").to_string()).or_default().insert(child.to_string());
        }
        tree
    }

    /// The state of worktree path `rel` in the tree (`-` when absent).
    pub fn state(&self, rel: &str) -> String {
        self.states.get(rel.trim_end_matches('/')).cloned().unwrap_or_else(|| cjin_rows::ABSENT.to_string())
    }
}
/// Python creates this directory beside a module when it first writes bytecode.
pub const BYTECODE_CACHE: &str = "__pycache__";

/// Only the exact cache directory names are disposable. Similarly named inputs still count.
pub fn python_cache(name: &str) -> bool {
    matches!(name, BYTECODE_CACHE | ".pytest_cache")
}
