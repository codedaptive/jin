use super::{
    absent_changed::absent_changed,
    change_time::change_time,
    changed_without_change_time::changed_without_change_time,
    folder_hash::folder_hash,
    in_repo::in_repo,
    kept_since::kept_since,
    names_changed::names_changed,
    Evaluator,
};
use cjin_rows::{left_out_read, Row, RowSource, RunEvidence, ABSENT, LIST, OUT, STAT, UNREADABLE, UNREADABLE_NAMES, WT};
use read_regular::{PathKind, PathShape};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub(super) fn changed_since(evaluator: &Evaluator, rows: &[Row], started: SystemTime, evidence: Option<&RunEvidence>) -> Option<String> {
    rows.iter()
        .filter(|r| {
            let path = evaluator.top.join(&r.name);
            match r.kind.as_str() {
                WT | LIST | STAT => in_repo(&path, &evaluator.top, &evaluator.real_top) || evaluator.declared_outside(&path),
                OUT => evaluator.declared_outside(&path),
                _ => false,
            }
        })
        .find(|r| {
            let path = evaluator.top.join(&r.name);
            let meta = std::fs::metadata(&path);
            match meta.as_ref().map_or_else(|e| PathShape::from(PathKind::from(e)), PathShape::from) {
                PathShape::Absent => r.hash != ABSENT && !left_out_read(r, &evaluator.left_out, &evaluator.tracked),
                PathShape::Unreadable => {
                    (folder_row(r) || !r.hash.starts_with(UNREADABLE)) && !left_out_read(r, &evaluator.left_out, &evaluator.tracked)
                }
                shape if r.kind != LIST && r.hash == ABSENT => absent_changed(shape, || made(&path, evidence)),
                shape if matches!(r.kind.as_str(), STAT | WT) && folder_hash(&r.hash) => shape != PathShape::Directory,
                _ if folder_row(r) => names_changed(evaluator, r, &path, started, evidence),
                _ => match change_time(&path) {
                    Some(time) => kept_since(Some(time), started)
                        || r.hash.starts_with(UNREADABLE) != super::denied_now::denied_now(&r.kind, &path),
                    None => changed_without_change_time(&r.hash, &evaluator.hashed_now(r), meta.as_ref().ok().and_then(|m| m.modified().ok()), started),
                },
            }
        })
        .map(|r| r.name.clone())
}

fn folder_row(r: &Row) -> bool {
    r.kind == LIST
        || (r.kind == OUT && (r.hash.starts_with("names:") || r.hash.starts_with(UNREADABLE_NAMES)))
}

fn made(path: &Path, evidence: Option<&RunEvidence>) -> bool {
    let (Some(run), Some(folder), Some(name)) = (evidence, path.parent(), path.file_name()) else { return false };
    spellings(folder.to_path_buf()).iter().map(|folder| folder.join(name))
        .filter(|spelled| !run.unresolved.contains(spelled))
        .any(|spelled| run.created.contains(&spelled) || run.renamed.contains_key(&spelled))
}

pub(super) fn spellings(folder: PathBuf) -> Vec<PathBuf> {
    let real = folder.canonicalize().unwrap_or_else(|_| folder.clone());
    vec![folder, real]
}
