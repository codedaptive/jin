use super::RowsOnce;
use cjin_evaluator::Evaluator;
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence, WatchRoots};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn rows(once: &RowsOnce) -> &Evaluator {
    match once.set_up() {
        Ok(evaluator) => evaluator,
        Err(fault) => std::panic::resume_unwind(Box::new(super::SetupFailed(fault))),
    }
}

impl WatchRoots for RowsOnce {
    fn watch_roots(&self, listing_roots: &[String], keep_going: &dyn Fn() -> bool) -> Vec<PathBuf> {
        rows(self).watch_roots(listing_roots, keep_going)
    }

    fn listing_links(&self, root: &str, keep_going: &dyn Fn() -> bool) -> Vec<(PathBuf, PathBuf)> {
        rows(self).listing_links(root, keep_going)
    }
}

impl RowSource for RowsOnce {
    fn top(&self) -> &Path {
        rows(self).top()
    }

    fn private(&self, path: &Path) -> bool {
        rows(self).private(path)
    }

    fn is_output(&self, path: &Path, created: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>) -> bool {
        rows(self).is_output(path, created, tracked)
    }

    fn absent_untracked(&self, tracked: &BTreeSet<String>, path: &Path) -> bool {
        rows(self).absent_untracked(tracked, path)
    }

    fn declared_outside(&self, path: &Path) -> bool {
        rows(self).declared_outside(path)
    }

    fn outside_fault(&self) -> Option<String> {
        rows(self).outside_fault()
    }

    fn forget(&self) {
        rows(self).forget()
    }

    fn outside_files(&self) -> Vec<String> {
        rows(self).outside_files()
    }

    fn passed_over(&self, rel: &str) -> bool {
        rows(self).passed_over(rel)
    }

    fn now(&self, kind: &str, name: &str) -> Row {
        rows(self).now(kind, name)
    }

    fn checked_now(&self, kind: &str, name: &str) -> String {
        rows(self).checked_now(kind, name)
    }

    fn current(&self, row: &Row) -> String {
        rows(self).current(row)
    }

    fn list_rows(&self, root: &str) -> Vec<Row> {
        rows(self).list_rows(root)
    }

    fn rows_from_reads(
        &self, reads: &BTreeSet<PathBuf>, kinds: &BTreeMap<PathBuf, &'static str>,
        failed_reads: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>, created: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        rows(self).rows_from_reads(reads, kinds, failed_reads, tracked, created)
    }

    fn changed_since(&self, rows_now: &[Row], started: SystemTime, evidence: Option<&RunEvidence>) -> Option<String> {
        rows(self).changed_since(rows_now, started, evidence)
    }
}
