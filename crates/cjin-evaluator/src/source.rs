//! Evaluate the files observed before and during a command.
use super::{
    rows_from_reads::{canonical, is_build_output, is_noise},
    Evaluator,
};
use cjin_rows::{ReadRows, Row, RowSource, ABSENT, LIST, OUT, STAT, WT};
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
    /// The first worktree input (of the build rows taken before the run, or of what the run read) modified since
    /// `started`: its result is thrown away, since it may have read a file in one state and be registered on another.
    fn changed_since(&self, rows: &[Row], started: SystemTime) -> Option<String> {
        rows.iter()
            .filter(|r| r.kind == WT || r.kind == LIST || r.kind == STAT)
            .find(|r| std::fs::metadata(self.top.join(&r.name)).and_then(|m| m.modified()).is_ok_and(|t| t >= started))
            .map(|r| r.name.clone())
    }

    /// A `list` row for `root` and every folder below it (hidden folders, `__pycache__` and `target` left out), so
    /// a new test file anywhere under a discovery root re-lists the source.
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
                let skip = name.starts_with('.') || cjin_tree::python_cache(&name) || name == "target";
                if !skip && entry.path().is_dir() {
                    pending.push(if rel.is_empty() || rel == "." { name } else { format!("{rel}/{name}") });
                }
            }
        }

        rows
    }
    /// Turns every read into a row by how it was used (`kinds`; a path with no kind was opened): a worktree path only
    /// looked at into a `stat` row (whether it exists, so a new module that would shadow an import is caught), a folder
    /// listed into a `list` row (its member names), a file opened into a `wt` row (its contents); a file outside the
    /// worktree into an `out` row only when `jin.toml` declares it under `outside`. Skips scratch files outside the
    /// worktree, a dedicated temporary folder inside it, Jin's private state, devices, git's own folders, build output
    /// under `target/`, bytecode caches, and cargo's own bookkeeping (its global cache, package lock, registry index
    /// and download cache; the sources it unpacks stay rows), and files the command created, unless `outside` declares
    /// the file: a declaration wins over every exclusion, a created file included. An existing worktree file that is
    /// not in `tracked` is refused.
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
                if rel.is_empty() || !declared && is_build_output(&rel) {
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
            } else if declared && read.is_file() {
                out.rows.push(self.now(OUT, &read.to_string_lossy()));
            }
        }
        self.exclude_outputs(&mut out.rows, &out.outputs);
        out.rows.sort();
        out.rows.dedup();
        out
    }
}
