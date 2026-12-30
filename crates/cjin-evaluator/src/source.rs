use super::{lookup_key::lookup_key, missing::missing, resolved::resolved, Evaluator};
use cjin_rows::{ReadRows, Row, RowSource, RunEvidence, LIST, UNREADABLE, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
impl RowSource for Evaluator {
    fn top(&self) -> &Path {
        &self.top
    }
    fn is_output(&self, path: &Path, created: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>) -> bool {
        cjin_rows::is_output_under(&[self.top.as_path(), resolved(&self.real_top, &self.top)], path, created, tracked)
    }
    fn private(&self, path: &Path) -> bool {
        self.private.as_ref().is_some_and(|dir| plain_path::plain(path).starts_with(dir))
    }

    fn declared_outside(&self, path: &Path) -> bool {
        super::stored::declared(&self.outside, path, &self.real)
    }

    fn forget(&self) {
        self.real.clear();
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).remove(&std::thread::current().id());
    }

    fn outside_files(&self) -> Vec<String> {
        self.outside_files.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn outside_fault(&self) -> Option<String> {
        let (first, _) = self.outside_faults.first()?;
        let causes: Vec<&str> = self.outside_faults.iter().map(|(_, cause)| cause.as_str()).collect();
        Some(first.error(&causes.join("\n")))
    }

    fn passed_over(&self, rel: &str) -> bool {
        self.path_passed_over(rel)
    }

    fn now(&self, kind: &str, name: &str) -> Row {
        let probe = Row::new(kind, name, "");
        let hash = self.fresh(&probe);
        Row::new(kind, name, hash)
    }

    fn current(&self, row: &Row) -> String {
        if super::stored::kept(row, &self.outside, &self.top, &self.real, &self.tracked) {
            return row.hash.clone();
        }
        self.fresh(row)
    }
    fn changed_since(&self, rows: &[Row], started: SystemTime, evidence: Option<&RunEvidence>) -> Option<String> {
        super::changed_since::changed_since(self, rows, started, evidence)
    }

    fn list_rows(&self, root: &str) -> Vec<Row> {
        let mut rows = Vec::new();
        self.walk_listing(root, &|| true, |rel, failed| {
            rows.push(if failed { Row::new(LIST, rel, UNREADABLE) } else { self.now(LIST, rel) });
        }, None);
        rows
    }

    fn rows_from_reads(
        &self,
        reads: &BTreeSet<PathBuf>,
        kinds: &BTreeMap<PathBuf, &'static str>,
        failed_reads: &BTreeSet<PathBuf>,
        tracked: &BTreeSet<String>,
        created: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        let mut out = ReadRows { rows: Vec::new(), untracked: Vec::new(), outputs: BTreeSet::new() };
        let temp = std::env::temp_dir();
        let temp = plain_path::canonical(&temp, missing).unwrap_or(temp);
        let owned: BTreeSet<_> = created
            .iter()
            .map(|p| plain_path::canonical(p, missing).unwrap_or_else(|_| plain_path::key_or_named(p, missing).0))
            .collect();
        for raw in reads {
            let kind = kinds.get(raw).copied().unwrap_or(WT);
            let read = if failed_reads.contains(&plain_path::plain(raw)) {
                Err(plain_path::plain(raw))
            } else {
                lookup_key(raw)
            };
            self.add_read(&mut out, kind, read, &temp, &owned, tracked);
        }
        self.exclude_outputs(&mut out.rows, &out.outputs);
        out.rows.sort();
        out.rows.dedup();
        out
    }
}

#[cfg(test)]
#[path = "source_tests.rs"]
mod source_tests;
