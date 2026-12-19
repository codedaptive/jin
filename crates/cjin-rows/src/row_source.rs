use crate::{ReadRows, Row, ABSENT, STAT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub trait RowSource {
    fn top(&self) -> &Path;
    fn private(&self, path: &Path) -> bool;
    fn is_output(&self, path: &Path, created: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>) -> bool {
        if created.is_empty() || !path.ancestors().any(|p| created.contains(p)) {
            return false;
        }
        if !created.contains(path) && path.components().any(|c| c == std::path::Component::ParentDir) {
            return false;
        }
        !path.strip_prefix(self.top()).is_ok_and(|p| tracked.contains(&p.to_string_lossy().replace('\\', "/")))
    }
    fn absent_untracked(&self, tracked: &BTreeSet<String>, path: &Path) -> bool {
        let name = match path.strip_prefix(self.top()) {
            Ok(relative) => {
                let name = relative.to_string_lossy().replace('\\', "/");
                if tracked.contains(&name) {
                    return false;
                }
                name
            }
            Err(_) => path.to_string_lossy().into_owned(),
        };
        self.now(STAT, &name).hash == ABSENT
    }
    fn declared_outside(&self, path: &Path) -> bool;
    fn declared_outside_rows(&self) -> Vec<Row> {
        Vec::new()
    }
    fn forget(&self);
    fn now(&self, kind: &str, name: &str) -> Row;
    fn checked_now(&self, kind: &str, name: &str) -> String {
        self.now(kind, name).hash
    }
    fn current(&self, row: &Row) -> String;
    fn list_rows(&self, root: &str) -> Vec<Row>;
    fn rows_from_reads(
        &self, reads: &BTreeSet<PathBuf>, kinds: &BTreeMap<PathBuf, &'static str>,
        tracked: &BTreeSet<String>, created: &BTreeSet<PathBuf>,
    ) -> ReadRows;
    fn changed_since(&self, rows: &[Row], started: SystemTime) -> Option<String>;
}

#[cfg(test)]
#[path = "absent_untracked_tests.rs"]
mod absent_untracked_tests;
