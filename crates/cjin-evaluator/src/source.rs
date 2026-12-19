//! Evaluate the files observed before and during a command.
use super::{
    became_unreadable::became_unreadable,
    has_tracked::has_tracked,
    rows_from_reads::{canonical, is_noise},
    set_aside::set_aside,
    Evaluator,
};
use cjin_rows::{is_build_output, is_unreadable, left_out_read, ReadRows, Row, RowSource, ABSENT, LIST, OUT, STAT, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
impl RowSource for Evaluator {
    fn top(&self) -> &Path {
        &self.top
    }
    /// Returns true for a path inside Jin’s own state folder.
    fn private(&self, path: &Path) -> bool {
        self.private.as_ref().is_some_and(|dir| path.starts_with(dir))
    }

    fn declared_outside(&self, path: &Path) -> bool {
        super::stored::declared(&self.outside, path)
    }

    /// The next evaluation on this worker reads the tree again after a test may have written.
    fn forget(&self) {
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).remove(&std::thread::current().id());
    }

    /// `row` with its hash now.
    fn now(&self, kind: &str, name: &str) -> Row {
        let probe = Row::new(kind, name, "");
        let hash = self.fresh(&probe);
        Row::new(kind, name, hash)
    }

    /// A kept row (`stored::kept`) and a session variable keep their stored hash; every other row is read again.
    fn current(&self, row: &Row) -> String {
        if super::stored::kept(row, &self.outside, &self.top) {
            return row.hash.clone();
        }
        self.fresh(row)
    }
    fn changed_since(&self, rows: &[Row], started: SystemTime) -> Option<String> {
        rows.iter()
            .filter(|r| match r.kind.as_str() {
                WT | LIST | STAT => true,
                OUT => self.declared_outside(Path::new(&r.name)),
                _ => false,
            })
            .find(|r| {
                let path = self.top.join(&r.name);
                match std::fs::metadata(&path) {
                    Ok(_) if r.kind == OUT && r.hash == ABSENT => true,
                    Ok(meta) => {
                        let was_unreadable = is_unreadable(&r.hash);
                        meta.modified().is_ok_and(|t| t >= started)
                            || ((r.kind == OUT || was_unreadable) && is_unreadable(&self.machine(r)) != was_unreadable)
                            || (!was_unreadable && r.hash != ABSENT && became_unreadable(&path, &meta))
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => !is_unreadable(&r.hash),
                    Err(_) => r.hash != ABSENT && !left_out_read(r, &self.left_out, &self.tracked),
                }
            })
            .map(|r| r.name.clone())
    }

    fn list_rows(&self, root: &str) -> Vec<Row> {
        let mut rows = Vec::new();
        let mut pending = vec![root.trim_end_matches('/').to_string()];
        while let Some(rel) = pending.pop() {
            if self.private(&self.top.join(&rel)) {
                continue;
            }
            rows.push(self.now(LIST, &rel));
            let Ok(entries) = std::fs::read_dir(self.top.join(&rel)) else { continue };
            for entry in entries.filter_map(|e| e.ok()) {
                let name = entry.file_name().to_string_lossy().into_owned();
                if cjin_tree::python_cache(&name) || !entry.path().is_dir() {
                    continue;
                }
                let hidden = name.starts_with('.');
                let child_rel = if rel.is_empty() || rel == "." { name } else { format!("{rel}/{name}") };
                if hidden && !has_tracked(&child_rel, &self.tracked) {
                    continue;
                }
                if !set_aside(&child_rel, &self.tracked) {
                    pending.push(child_rel);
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
            if !declared && (self.private(&read) || is_noise(&read, &temp, &self.top)) {
                continue;
            }
            let output = !declared && self.is_output(&read, &owned, tracked);
            if let Ok(rel) = read.strip_prefix(&self.top) {
                let rel = rel.to_string_lossy().replace('\\', "/");
                if rel.is_empty() || !declared && is_build_output(&rel, tracked) {
                    continue;
                }
                if output {
                    out.outputs.insert(rel);
                    continue;
                }
                let row = self.now(kind, &rel);
                if row.kind == WT && row.hash != ABSENT && row.hash != cjin_rows::DIRECTORY && !declared && !tracked.contains(&rel) {
                    out.untracked.push(rel);
                    continue;
                }
                out.rows.push(row);
            } else if declared && (read.is_file() || !read.exists()) {
                out.rows.push(self.now(OUT, &read.to_string_lossy()));
            }
        }
        self.exclude_outputs(&mut out.rows, &out.outputs);
        out.rows.sort();
        out.rows.dedup();
        out
    }
}
