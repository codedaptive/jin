use super::{path_state::path_state, platform};
use cjin_rows::{session, Row, DECL, ENV, LIST, OUT, STAT, WT};
use read_regular::PathShape;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Evaluator {
    pub(super) separate: BTreeSet<String>,
    pub(super) top: PathBuf,
    pub(super) real_top: Result<PathBuf, String>,
    pub(super) private: Option<PathBuf>,
    pub(super) cache: Mutex<HashMap<std::thread::ThreadId, HashMap<(String, String), String>>>,
    pub(super) tracked: BTreeSet<String>,
    pub(super) commit: Option<cjin_tree::CommitTree>,
    pub(super) visible: Option<cjin_tree::CommitTree>,
    pub(super) entries: Vec<PathBuf>,
    pub(super) outside: Vec<PathBuf>,
    pub(super) walks: Mutex<BTreeMap<PathBuf, String>>,
    pub(super) outside_files: Mutex<Vec<String>>,
    pub(super) outside_roots: Mutex<std::sync::Arc<[(PathBuf, PathBuf)]>>,
    pub(super) watch_aliases: super::WatchAliases,
    pub(super) outside_faults: Vec<(cjin_cases::ToolFault, String)>,
    pub(super) left_out: BTreeSet<String>,
    pub(super) ignored: BTreeSet<String>,
    pub(super) real: super::real_paths::RealPaths,
}

impl Evaluator {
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

    pub fn with_outside(mut self, entries: &[String], home: Option<&std::ffi::OsStr>) -> Self {
        self.entries.clear();
        self.outside_faults.clear();
        for entry in entries {
            match cjin_cases::outside_name(&self.top, home, entry) {
                Ok(path) => self.entries.push(path),
                Err(fault) => self.outside_faults.push(fault),
            }
        }
        self.outside = super::stored::resolve(&self.entries);
        self.walk_outside();
        self
    }

    pub fn watch_aliases(&self) -> super::WatchAliases {
        self.watch_aliases.clone()
    }

    pub fn with_left_out(mut self, left_out: &BTreeSet<String>) -> Self {
        self.left_out = left_out.clone();
        self
    }

    pub fn with_ignored(mut self, ignored: &BTreeSet<String>) -> Self {
        self.ignored = ignored.clone();
        self
    }

    pub fn excluding(mut self, state: PathBuf) -> Self {
        self.private = Some(plain_path::plain(&state));
        self
    }

    pub(super) fn fresh(&self, row: &Row) -> String {
        if row.kind == LIST && row.hash.contains('/') {
            return self.hashed_now(row);
        }
        let key = (row.kind.clone(), row.name.clone());
        let thread = std::thread::current().id();
        if let Some(hash) = self.cache.lock().unwrap_or_else(|e| e.into_inner()).get(&thread).and_then(|rows| rows.get(&key)) {
            return hash.clone();
        }
        let hash = self.hashed_now(row);
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).entry(thread).or_default().insert(key, hash.clone());
        hash
    }

    pub(super) fn machine(&self, row: &Row) -> String {
        match row.kind.as_str() {
            WT => path_state(&self.top.join(&row.name)),
            OUT => {
                let path = Path::new(&row.name);
                let hash = self.walks.lock().unwrap_or_else(|e| e.into_inner()).get(path).cloned();
                hash.unwrap_or_else(|| path_state(path))
            }
            LIST => self.names_now(&row.name),
            STAT => exists_as(&self.top.join(&row.name)),
            session::READ => std::env::var_os(&row.name).map_or_else(|| cjin_rows::ABSENT.into(),
                |value| cjin_rows::program_hash(value.as_encoded_bytes())),
            ENV => cjin_rows::env_digest(std::env::var_os(&row.name).as_ref().map(|value| value.as_encoded_bytes())),
            DECL if row.isolation_file().is_some() => Row::isolation(row.isolation_file().unwrap(), &self.separate, false).hash,
            DECL if row.name == "platform" => platform(),
            _ => "?".to_string(),
        }
    }
}

fn exists_as(path: &Path) -> String {
    match read_regular::shape(path) {
        PathShape::Regular => "f".into(),
        PathShape::Directory => "d".into(),
        PathShape::Absent => cjin_rows::ABSENT.into(),
        PathShape::Special | PathShape::Unreadable => cjin_rows::UNREADABLE.into(),
    }
}
