//! Rows from what a traced run read.

use super::{Evaluator, Row, LIST, OUT, STAT, WT};
use procio::ReadKind;
use std::collections::BTreeMap;
use crate::repo::ABSENT;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// A traced run's reads as rows, and the reads Jin refuses: worktree files git does not track.
pub struct ReadRows {
    pub rows: Vec<Row>,
    pub untracked: Vec<String>,
}

/// Turns every read into a row by how it was used (`kinds`; a path with no kind was opened): a worktree path only
/// looked at into a `stat` row (whether it exists, so a new module that would shadow an import is caught), a folder
/// listed into a `list` row (its member names), a file opened into a `wt` row (its contents); a file outside the
/// worktree into an `out` row. Left out: the
/// temporary folders and `skip` (the test's scratch home), devices, git's own folders, build output under
/// `target/`, bytecode caches, and cargo's own bookkeeping (its global cache, package lock, registry index and
/// download cache; the sources it unpacks stay rows). An existing worktree file that is not in `tracked` is refused.
pub fn rows_from_reads(
    reads: &BTreeSet<PathBuf>,
    kinds: &BTreeMap<PathBuf, ReadKind>,
    evaluator: &Evaluator,
    tracked: &BTreeSet<String>,
    skip: &[PathBuf],
) -> ReadRows {
    let mut out = ReadRows { rows: Vec::new(), untracked: Vec::new() };
    let temp = std::env::temp_dir();
    for raw in reads {
        let kind = kinds.get(raw).copied().unwrap_or(ReadKind::Open);
        let read = canonical(raw);
        if is_noise(&read, &temp, skip) {
            continue;
        }
        if let Ok(rel) = read.strip_prefix(&evaluator.top) {
            let rel = rel.to_string_lossy().replace('\\', "/");
            if rel.is_empty() || is_build_output(&rel) {
                continue;
            }
            let row = match kind {
                ReadKind::Probe => evaluator.now(STAT, &rel),
                ReadKind::List => evaluator.now(LIST, &rel),
                ReadKind::Open => evaluator.now(WT, &rel),
            };
            if row.kind == WT && row.hash != ABSENT && row.hash != crate::repo::DIRECTORY && !tracked.contains(&rel) {
                out.untracked.push(rel);
                continue;
            }
            out.rows.push(row);
        } else if read.is_file() {
            out.rows.push(evaluator.now(OUT, read.to_string_lossy()));
        }
    }
    out.rows.sort();
    out.rows.dedup();
    out
}

fn canonical(path: &Path) -> PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => std::fs::canonicalize(parent).map_or_else(|_| path.to_path_buf(), |p| p.join(name)),
        _ => path.to_path_buf(),
    }
}

fn is_noise(path: &Path, temp: &Path, skip: &[PathBuf]) -> bool {
    let text = path.to_string_lossy();
    path.starts_with(temp)
        || skip.iter().any(|s| path.starts_with(s))
        || ["/dev/", "/tmp/", "/private/tmp/", "/private/var/folders/", "/var/folders/", "/proc/", "/System/"]
            .iter()
            .any(|p| text.starts_with(p))
        || text.contains("/__pycache__")
        || text.contains("/.pytest_cache")
        || [".cargo/.global-cache", ".cargo/.package-cache", ".cargo/registry/index/", ".cargo/registry/cache/", ".cargo/git/db/"]
            .iter()
            .any(|cargo_state| text.contains(cargo_state))
}

fn is_build_output(rel: &str) -> bool {
    let first = rel.split('/').next().unwrap_or("");
    [".git", ".jj", "target"].contains(&first) || rel.contains("/target/")
}
