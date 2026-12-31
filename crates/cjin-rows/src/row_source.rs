use crate::{ReadRows, Row, RunEvidence, ABSENT, STAT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub trait RowSource {
    fn top(&self) -> &Path;
    fn private(&self, path: &Path) -> bool;
    fn is_output(&self, path: &Path, created: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>) -> bool {
        crate::is_output_under(&[self.top()], path, created, tracked)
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
    fn forget(&self);
    fn walk_outside_again(&self) {}
    fn outside_files(&self) -> Vec<String> {
        Vec::new()
    }
    fn outside_fault(&self) -> Option<String> {
        None
    }
    fn passed_over(&self, _rel: &str) -> bool {
        false
    }
    fn now(&self, kind: &str, name: &str) -> Row;
    fn checked_now(&self, kind: &str, name: &str) -> String {
        self.now(kind, name).hash
    }
    fn current(&self, row: &Row) -> String;
    fn list_rows(&self, root: &str) -> Vec<Row>;
    fn rows_from_reads(
        &self, reads: &BTreeSet<PathBuf>, kinds: &BTreeMap<PathBuf, &'static str>,
        failed_reads: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>, created: &BTreeSet<PathBuf>,
    ) -> ReadRows;
    fn changed_since(&self, rows: &[Row], started: SystemTime, evidence: Option<&RunEvidence>) -> Option<String>;
}

#[cfg(test)]
#[path = "absent_untracked_tests.rs"]
mod absent_untracked_tests;
