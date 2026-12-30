use crate::{folder_hash::folder_hash, kept_since::kept_since, made_path::made_path, own_names::own_names};
use cjin_rows::{watch_touches, Row, RunEvidence, WatchJudgment, WatchReport, ABSENT, LIST, OUT, STAT, WT};
use std::collections::BTreeSet;
use std::path::Path;
use std::slice::from_ref;
use std::time::{Instant, SystemTime};

pub fn judge_watch_reports(
    top: &Path,
    (wall, start): (SystemTime, Instant),
    reads: &[Row],
    evidence: &RunEvidence,
    reports: &[WatchReport],
    mut change_time: impl FnMut(&Path) -> Option<SystemTime>,
    mut folder_changed: impl FnMut(&Path, &Result<BTreeSet<String>, String>, &Row, &RunEvidence) -> bool,
) -> WatchJudgment {
    if reports.iter().any(|report| loss_covers(report, start, top, reads)) {
        return WatchJudgment::Lost;
    }
    let changed = reports.iter().find_map(|report| match report {
        WatchReport::Written { received, path } if *received > start => {
            (write_touches(top, path, reads, evidence) && kept_since(change_time(path), wall)).then_some(path)
        }
        WatchReport::Named { received, path } if *received > start => {
            (watch_touches(top, path, reads) && !own_names(evidence).any(|name| name == path)).then_some(path)
        }
        WatchReport::Folder { received, folder, names } if *received > start => reads.iter()
            .filter(|row| folder_matches(top, folder, row))
            .any(|row| folder_changed(folder, names, row, evidence))
            .then_some(folder),
        _ => None,
    });
    changed.map_or(WatchJudgment::Kept, |path| WatchJudgment::Changed(path.clone()))
}

fn loss_covers(report: &WatchReport, start: Instant, top: &Path, reads: &[Row]) -> bool {
    let WatchReport::Lost { received, folder, .. } = report else { return false };
    *received > start && folder.as_deref().is_none_or(|folder| {
        reads.iter().filter_map(super::input_path).any(|path| top.join(path).starts_with(folder))
    })
}

fn write_touches(top: &Path, path: &Path, reads: &[Row], evidence: &RunEvidence) -> bool {
    reads.iter().any(|row| {
        row.kind != LIST && !folder_hash(&row.hash)
            && watch_touches(top, path, from_ref(row))
            && (row.hash != ABSENT || !made_path(path, evidence))
    })
}

fn folder_matches(top: &Path, folder: &Path, row: &Row) -> bool {
    match row.kind.as_str() {
        LIST => top.join(&row.name) == folder,
        OUT if folder_hash(&row.hash) => watch_touches(top, folder, from_ref(row)),
        WT | STAT | OUT => top.join(&row.name).parent() == Some(folder),
        _ => false,
    }
}
