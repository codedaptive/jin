use super::{canonical::canonical, child_rel::child_rel, folder_hash::folder_hash, has_tracked::has_tracked, is_noise::is_noise, resolved::resolved, Evaluator};
use cjin_rows::{is_build_output, ReadRows, Row, RowSource, ABSENT, LIST, OUT, UNREADABLE, WT};
use read_regular::PathShape;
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
    /// Returns true for a path inside Jin’s own state folder.
    fn private(&self, path: &Path) -> bool {
        self.private.as_ref().is_some_and(|dir| path.starts_with(dir))
    }

    fn declared_outside(&self, path: &Path) -> bool {
        super::stored::declared(&self.outside, path, &self.real)
    }

    fn forget(&self) {
        self.real.clear();
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).remove(&std::thread::current().id());
    }

    fn walk_outside_again(&self) {
        self.walk_outside()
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
    fn changed_since(&self, rows: &[Row], started: SystemTime) -> Option<String> {
        super::changed_since::changed_since(self, rows, started)
    }

    fn list_rows(&self, root: &str) -> Vec<Row> {
        let mut rows = Vec::new();
        let root = root.trim_end_matches('/');
        let mut pending = vec![cjin_rows::written_name(root).to_string()];
        while let Some(rel) = pending.pop() {
            if self.private(&self.top.join(&rel)) {
                continue;
            }
            rows.push(self.now(LIST, &rel));
            let Ok(entries) = std::fs::read_dir(self.top.join(&rel)) else { continue };
            for entry in entries.filter_map(|e| e.ok()) {
                if read_regular::shape(&entry.path()) != PathShape::Directory {
                    continue;
                }
                let child = child_rel(&rel, &entry.file_name().to_string_lossy());
                if !self.passes_over(&child, true) {
                    pending.push(child);
                }
            }
        }

        rows
    }

    fn rows_from_reads(
        &self,
        reads: &BTreeSet<PathBuf>,
        kinds: &BTreeMap<PathBuf, &'static str>,
        tracked: &BTreeSet<String>,
        created: &BTreeSet<PathBuf>,
    ) -> ReadRows {
        let mut out = ReadRows { rows: Vec::new(), untracked: Vec::new(), outputs: BTreeSet::new() };
        let temp = std::env::temp_dir();
        let temp = temp.canonicalize().unwrap_or(temp);
        let owned: BTreeSet<_> = created.iter().map(|p| canonical(p)).collect();
        for raw in reads {
            let kind = kinds.get(raw).copied().unwrap_or(WT);
            let read = canonical(raw);
            let declared = self.declared_outside(&read);
            if declared {
                out.rows.extend(self.folder_rows(&read));
            }
            if !declared && (self.private(&read) || is_noise(&read, &temp, || resolved(&self.real_top, &self.top))) {
                continue;
            }
            let real_top = resolved(&self.real_top, &self.top);
            let output = !declared && self.is_output(&read, &owned, tracked);
            if let Ok(rel) = read.strip_prefix(real_top) {
                let rel = rel.to_string_lossy().replace('\\', "/");
                if rel.is_empty() || !declared && !has_tracked(&rel, tracked) && is_build_output(&rel, tracked) {
                    continue;
                }
                if output {
                    out.outputs.insert(rel);
                    continue;
                }
                let row = self.now(kind, &rel);
                if row.kind == WT && row.hash != ABSENT && !folder_hash(&row.hash) && !row.hash.starts_with(UNREADABLE) && !declared && !tracked.contains(&rel) && !self.ignored.contains(&rel) {
                    out.untracked.push(rel);
                    continue;
                }
                out.rows.push(row);
            } else if declared {
                let row = self.now(OUT, &super::declared_name::declared_name(&self.entries, &read).to_string_lossy());
                if row.hash != cjin_rows::DIRECTORY {
                    out.rows.push(row);
                }
            }
        }
        self.exclude_outputs(&mut out.rows, &out.outputs);
        out.rows.sort();
        out.rows.dedup();
        out
    }
}

#[cfg(all(test, unix))]
#[path = "source_tests.rs"]
mod source_tests;
