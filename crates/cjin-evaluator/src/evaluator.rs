//! A row's hash now.

use super::list_state::list_state;
use super::{path_state::path_state, platform};
use cjin_rows::{session, Row, DECL, ENV, LIST, OUT, STAT, WT};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Evaluates rows against the current tree and machine, each (kind, name) once per invocation. With `commit`,
/// worktree rows are evaluated against that commit's tree instead (`proven <commit>`); rows outside the worktree
/// always against this machine.
pub struct Evaluator {
    pub(super) separate: BTreeSet<String>,
    pub(super) top: PathBuf,
    pub(super) private: Option<PathBuf>,
    // Each recording worker resets only its own view before and after a trace.
    pub(super) cache: Mutex<HashMap<std::thread::ThreadId, HashMap<(String, String), String>>>,
    pub(super) tracked: BTreeSet<String>,
    pub(super) commit: Option<cjin_tree::CommitTree>,
    /// The worktree's folders' member names as git sees them (tracked and untracked, not ignored).
    pub(super) visible: Option<cjin_tree::CommitTree>,
    /// `jin.toml`'s `outside` entries, resolved (`stored::resolve`).
    pub(super) outside: Vec<PathBuf>,
}

impl Evaluator {
    /// Evaluates the worktree with filesystem listings.
    pub fn new(top: &Path) -> Evaluator {
        Evaluator { separate: BTreeSet::new(), private: None, top: top.to_path_buf(), cache: Mutex::new(HashMap::new()),
            tracked: BTreeSet::new(), commit: None, visible: None, outside: Vec::new() }
    }

    /// An evaluator of the worktree whose listings are taken from `visible` (git's view of its files).
    pub fn with_visible(top: &Path, visible: cjin_tree::CommitTree, tracked: &BTreeSet<String>) -> Evaluator {
        Evaluator { tracked: tracked.clone(), visible: Some(visible), ..Self::new(top) }
    }

    /// An evaluator of worktree rows against `tree`.
    pub fn at_commit(top: &Path, tree: cjin_tree::CommitTree) -> Evaluator {
        Evaluator { commit: Some(tree), ..Self::new(top) }
    }

    /// Reopen only the files whose requested isolation changed.
    pub fn with_isolation(mut self, files: &[String]) -> Self {
        self.separate.extend(files.iter().cloned());
        self
    }

    /// Files under one of `entries` (`jin.toml`'s `outside`) make a result stale when they change; no other file
    /// outside the worktree does.
    pub fn with_outside(mut self, entries: &[String]) -> Self {
        self.outside = super::stored::resolve(&self.top, entries);
        self
    }

    /// Omits Jin's state directory from discovery and traced inputs.
    pub fn excluding(mut self, state: PathBuf) -> Self {
        self.private = Some(state);
        self
    }

    /// Computes a plain row's hash and caches it until the next reset. A kept row (`stored::kept`) and a session
    /// variable keep their stored hash, so neither ever makes a result stale.
    pub fn current(&self, row: &Row) -> String {
        if super::stored::kept(row, &self.outside) {
            return row.hash.clone();
        }
        self.fresh(row)
    }

    /// A row's hash now, read again even for a kept row; a session variable keeps its stored hash.
    pub(super) fn fresh(&self, row: &Row) -> String {
        if row.kind == ENV && session::volatile(&row.name) {
            return row.hash.clone();
        }
        // Two tests can list the same directory and leave different files.
        if row.kind == LIST {
            if let Some((_, excluded)) = row.hash.split_once('/') {
                return self.filtered_listing(&row.name, excluded);
            }
        }
        let key = (row.kind.clone(), row.name.clone());
        let thread = std::thread::current().id();
        if let Some(hash) = self.cache.lock().unwrap_or_else(|e| e.into_inner()).get(&thread).and_then(|rows| rows.get(&key)) {
            return hash.clone();
        }
        let hash = match (row.kind.as_str(), &self.commit) {
            (WT, Some(tree)) => tree.state(&row.name),
            (STAT, Some(tree)) => match tree.state(&row.name).as_str() {
                "-" => "-".into(),
                "d" => "d".into(),
                _ => "f".into(),
            },
            (LIST, Some(tree)) => tree.list(&row.name),
            (LIST, None) if self.visible.is_some() => self.visible.as_ref().map_or_else(String::new, |v| v.list(&row.name)),
            _ => self.machine(row),
        };
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).entry(thread).or_default().insert(key, hash.clone());
        hash
    }

    /// The hash of `row` in the worktree and on this machine.
    fn machine(&self, row: &Row) -> String {
        match row.kind.as_str() {
            WT => path_state(&self.top.join(&row.name), false),
            OUT => path_state(Path::new(&row.name), true),
            LIST => list_state(&self.top.join(&row.name)),
            STAT => exists_as(&self.top.join(&row.name)),
            session::READ => std::env::var_os(&row.name).map_or_else(|| cjin_rows::ABSENT.into(),
                |value| cjin_rows::program_hash(value.as_encoded_bytes())),
            ENV => std::env::var(&row.name).unwrap_or_else(|_| "-".to_string()),
            DECL if row.isolation_file().is_some() => Row::isolation(row.isolation_file().unwrap(), &self.separate, false).hash,
            DECL if row.name == "platform" => platform(),
            _ => "?".to_string(),
        }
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
