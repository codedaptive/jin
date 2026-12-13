//! A commit's tree, as row states.

use crate::repo::git_lines;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Every path of a commit's tree and its state as `path_state` would give it in a worktree checked out there: a
/// blob's id (with `+x` when executable), `d` for a folder; and each folder's member names.
pub struct CommitTree {
    pub states: BTreeMap<String, String>,
    pub members: BTreeMap<String, BTreeSet<String>>,
}

impl CommitTree {
    /// The tree of `commit` in the repository at `top` (`git ls-tree -r -t`).
    pub fn read(top: &Path, commit: &str) -> Result<CommitTree, String> {
        let mut tree = CommitTree { states: BTreeMap::new(), members: BTreeMap::new() };
        tree.members.insert(String::new(), BTreeSet::new());
        for line in git_lines(top, &["ls-tree", "-r", "-t", "--full-tree", commit])? {
            let Some((meta, path)) = line.split_once('\t') else { continue };
            let fields: Vec<&str> = meta.split(' ').collect();
            let [mode, kind, oid] = fields[..] else { continue };
            let state = match kind {
                "tree" => "d".to_string(),
                _ if mode == "100755" => format!("{oid}+x"),
                _ => oid.to_string(),
            };
            tree.states.insert(path.to_string(), state);
            let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
            tree.members.entry(parent.to_string()).or_default().insert(name.to_string());
        }
        Ok(tree)
    }

    /// The member names of every folder holding one of `paths` (worktree-relative files), for listing rows of a
    /// worktree: git's view (tracked and untracked files that are not ignored), so build output and git's own
    /// folders never change a listing, and a worktree lists the same names its commit would.
    pub fn from_paths<'a>(paths: impl Iterator<Item = &'a String>) -> CommitTree {
        let mut tree = CommitTree { states: BTreeMap::new(), members: BTreeMap::new() };
        tree.members.insert(String::new(), BTreeSet::new());
        for path in paths {
            let mut child = path.trim_end_matches('/');
            while let Some((parent, name)) = child.rsplit_once('/') {
                tree.members.entry(parent.to_string()).or_default().insert(name.to_string());
                child = parent;
            }
            tree.members.entry(String::new()).or_default().insert(child.to_string());
        }
        tree
    }

    /// The state of worktree path `rel` in the tree (`-` when absent).
    pub fn state(&self, rel: &str) -> String {
        self.states.get(rel.trim_end_matches('/')).cloned().unwrap_or_else(|| crate::repo::ABSENT.to_string())
    }

    /// The `list_state` of folder `rel` in the tree.
    pub fn list(&self, rel: &str) -> String {
        let key = if rel == "." { "" } else { rel.trim_end_matches('/') };
        let Some(names) = self.members.get(key) else { return crate::repo::ABSENT.to_string() };
        let mut hasher = Sha256::new();
        for name in names.iter().filter(|n| *n != "__pycache__" && *n != ".pytest_cache") {
            hasher.update(name.as_bytes());
            hasher.update([0u8]);
        }
        hasher.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect()
    }
}
