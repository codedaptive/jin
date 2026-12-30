use crate::bounded_rows::BoundedRows;
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

impl RowSource for BoundedRows<'_> {
    fn top(&self) -> &Path {
        self.rows.top()
    }

    fn private(&self, path: &Path) -> bool {
        self.rows.private(path)
    }

    fn is_output(&self, path: &Path, created: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>) -> bool {
        self.rows.is_output(path, created, tracked)
    }

    fn absent_untracked(&self, tracked: &BTreeSet<String>, path: &Path) -> bool {
        self.rows.absent_untracked(tracked, path)
    }

    fn declared_outside(&self, path: &Path) -> bool {
        self.rows.declared_outside(path)
    }

    fn forget(&self) {
        self.rows.forget()
    }

    fn walk_outside_again(&self) {
        self.rows.walk_outside_again()
    }

    fn outside_files(&self) -> Vec<String> {
        self.rows.outside_files()
    }

    fn outside_fault(&self) -> Option<String> {
        self.rows.outside_fault()
    }

    fn passed_over(&self, rel: &str) -> bool {
        self.rows.passed_over(rel)
    }

    fn now(&self, kind: &str, name: &str) -> Row {
        self.rows.now(kind, name)
    }

    fn current(&self, row: &Row) -> String {
        self.check(row, || self.rows.current(row))
    }

    fn checked_now(&self, kind: &str, name: &str) -> String {
        self.check(&Row::new(kind, name, ""), || self.rows.now(kind, name).hash)
    }

    fn list_rows(&self, root: &str) -> Vec<Row> {
        self.timed(|| self.rows.list_rows(root))
    }

    fn rows_from_reads(
        &self,
        reads: &BTreeSet<PathBuf>,
        kinds: &BTreeMap<PathBuf, &'static str>,
        failed_reads: &BTreeSet<PathBuf>,
        tracked: &BTreeSet<String>,
        created: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        self.rows.rows_from_reads(reads, kinds, failed_reads, tracked, created)
    }

    fn changed_since(&self, rows: &[Row], started: SystemTime, evidence: Option<&RunEvidence>) -> Option<String> {
        self.rows.changed_since(rows, started, evidence)
    }
}
