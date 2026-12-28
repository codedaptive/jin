use super::{
    change_time::change_time,
    changed_without_change_time::changed_without_change_time,
    folder_hash::folder_hash,
    kept_since::kept_since,
    Evaluator,
};
use cjin_rows::{left_out_read, Row, RowSource, ABSENT, LIST, OUT, STAT, UNREADABLE, UNREADABLE_NAMES, WT};
use read_regular::{PathKind, PathShape};
use std::path::Path;
use std::time::SystemTime;

pub(super) fn changed_since(evaluator: &Evaluator, rows: &[Row], started: SystemTime) -> Option<String> {
    rows.iter()
        .filter(|r| match r.kind.as_str() {
            WT | LIST | STAT => true,
            OUT => evaluator.declared_outside(Path::new(&r.name)),
            _ => false,
        })
        .find(|r| {
            let path = evaluator.top.join(&r.name);
            let meta = std::fs::metadata(&path);
            match meta.as_ref().map_or_else(|e| PathShape::from(PathKind::from(e)), PathShape::from) {
                PathShape::Absent => r.hash != ABSENT && !left_out_read(r, &evaluator.left_out, &evaluator.tracked),
                PathShape::Unreadable => {
                    !r.hash.starts_with(UNREADABLE) && !left_out_read(r, &evaluator.left_out, &evaluator.tracked)
                }
                _ if r.kind == OUT && r.hash == ABSENT => true,
                shape if matches!(r.kind.as_str(), STAT | WT) && folder_hash(&r.hash) => shape != PathShape::Directory,
                _ if folder_row(r) => names_changed(evaluator, r, &path),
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

fn names_changed(evaluator: &Evaluator, r: &Row, path: &Path) -> bool {
    let (now, denied) = if r.kind == OUT {
        let now = evaluator.outside_walk(path).0;
        let denied = now.starts_with(UNREADABLE);
        (now, denied)
    } else {
        let now = evaluator.hashed_now(r);
        let denied = now.starts_with(UNREADABLE);
        (now, denied)
    };
    let was = r.hash.starts_with(UNREADABLE);
    was != denied || (!was && !denied && now != r.hash)
}
