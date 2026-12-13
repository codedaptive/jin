//! A row's hash now.

use super::{list_state, version_of, Row, DECL, ENV, LIST, OUT, STAT, WT};
use crate::repo::{path_state, platform};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Evaluates rows against the current tree and machine, each (kind, name) once per invocation.
pub struct Evaluator {
    pub top: PathBuf,
    cache: Mutex<HashMap<(String, String), String>>,
}

impl Evaluator {
    pub fn new(top: &Path) -> Evaluator {
        Evaluator { top: top.to_path_buf(), cache: Mutex::new(HashMap::new()) }
    }

    /// The hash `row`'s kind and name have now.
    pub fn current(&self, row: &Row) -> String {
        let key = (row.kind.clone(), row.name.clone());
        if let Some(hash) = self.cache.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return hash.clone();
        }
        let hash = match row.kind.as_str() {
            WT => path_state(&self.top.join(&row.name), false),
            OUT => path_state(Path::new(&row.name), true),
            LIST => list_state(&self.top.join(&row.name)),
            STAT => exists_as(&self.top.join(&row.name)),
            ENV => std::env::var(&row.name).unwrap_or_else(|_| "-".to_string()),
            DECL if row.name == "platform" => platform(),
            DECL => row.name.strip_prefix("version:").map_or_else(|| "?".to_string(), version_of),
            _ => "?".to_string(),
        };
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).insert(key, hash.clone());
        hash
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
