//! A row's hash now.

use super::{digest, list_state, version_of, Row, DECL, ENV, GROUP, LIST, OUT, STAT, WT};
use crate::repo::{path_state, platform};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Evaluates rows against the current tree and machine, each (kind, name) once per invocation. With `commit`,
/// worktree rows are evaluated against that commit's tree instead (`proven <commit>`); rows outside the worktree
/// always against this machine.
pub struct Evaluator {
    pub top: PathBuf,
    cache: Mutex<HashMap<(String, String), String>>,
    commit: Option<super::CommitTree>,
    /// The worktree's folders' member names as git sees them (tracked and untracked, not ignored).
    visible: Option<super::CommitTree>,
    /// The members of each stored group, by (name, hash).
    groups: Mutex<HashMap<(String, String), Vec<Row>>>,
}

impl Evaluator {
    pub fn new(top: &Path) -> Evaluator {
        Evaluator { top: top.to_path_buf(), cache: Mutex::new(HashMap::new()), commit: None, visible: None, groups: Mutex::new(HashMap::new()) }
    }

    /// An evaluator of the worktree whose listings are taken from `visible` (git's view of its files).
    pub fn with_visible(top: &Path, visible: super::CommitTree) -> Evaluator {
        Evaluator { top: top.to_path_buf(), cache: Mutex::new(HashMap::new()), commit: None, visible: Some(visible), groups: Mutex::new(HashMap::new()) }
    }

    /// An evaluator of worktree rows against `tree`.
    pub fn at_commit(top: &Path, tree: super::CommitTree) -> Evaluator {
        Evaluator { top: top.to_path_buf(), cache: Mutex::new(HashMap::new()), commit: Some(tree), visible: None, groups: Mutex::new(HashMap::new()) }
    }

    /// Makes the stored groups' members known, so group rows can be evaluated.
    pub fn add_groups(&self, groups: HashMap<(String, String), Vec<Row>>) {
        self.groups.lock().unwrap_or_else(|e| e.into_inner()).extend(groups);
    }

    /// The hash `row`'s kind and name have now. A group row is the digest of its stored members' hashes now
    /// (`?`, never equal, when its members are not known).
    pub fn current(&self, row: &Row) -> String {
        if row.kind == GROUP {
            let members = self.groups.lock().unwrap_or_else(|e| e.into_inner()).get(&(row.name.clone(), row.hash.clone())).cloned();
            return match members {
                Some(members) => digest(&members.iter().map(|m| Row::new(&m.kind, m.name.clone(), self.current(m))).collect::<Vec<_>>()),
                None => "?".to_string(),
            };
        }
        let key = (row.kind.clone(), row.name.clone());
        if let Some(hash) = self.cache.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return hash.clone();
        }
        let hash = match (row.kind.as_str(), &self.commit) {
            (WT, Some(tree)) => tree.state(&row.name),
            (STAT, Some(tree)) => match tree.state(&row.name).as_str() { "-" => "-".into(), "d" => "d".into(), _ => "f".into() },
            (LIST, Some(tree)) => tree.list(&row.name),
            (LIST, None) if self.visible.is_some() => self.visible.as_ref().map_or_else(String::new, |v| v.list(&row.name)),
            _ => self.machine(row),
        };
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).insert(key, hash.clone());
        hash
    }

    /// The hash of `row` in the worktree and on this machine.
    fn machine(&self, row: &Row) -> String {
        match row.kind.as_str() {
            WT => path_state(&self.top.join(&row.name), false),
            OUT => path_state(Path::new(&row.name), true),
            LIST => list_state(&self.top.join(&row.name)),
            STAT => exists_as(&self.top.join(&row.name)),
            ENV => std::env::var(&row.name).unwrap_or_else(|_| "-".to_string()),
            DECL if row.name == "platform" => platform(),
            DECL => row.name.strip_prefix("version:").map_or_else(|| "?".to_string(), version_of),
            _ => "?".to_string(),
        }
    }

    /// Forgets every hash, so the next evaluation reads the tree again (after a test ran and may have written).
    pub fn forget(&self) {
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    /// `row` with its hash now.
    pub fn now(&self, kind: &str, name: impl AsRef<str>) -> Row {
        let name = name.as_ref();
        let probe = Row::new(kind, name, "");
        let hash = self.current(&probe);
        Row::new(kind, name, hash)
    }
}

/// `f` for a file, `d` for a folder, `-` when absent.
fn exists_as(path: &Path) -> String {
    match std::fs::metadata(path) {
        Ok(m) if m.is_dir() => "d".into(),
        Ok(_) => "f".into(),
        Err(_) => "-".into(),
    }
}
