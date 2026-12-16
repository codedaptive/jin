//! What a row the procedure adds to a result stands for now (rulings 8 and 32).
use cjin_cases::ZoneConfig;
use cjin_repo::FileStates;
use cjin_rows::{Row, RowSource, ABSENT, CLAIM, NODE, WT};

/// What `file` holds now, as a worktree row's state: its bytes on disk, or, for a file a sparse checkout leaves out
/// (`states` has its index entry), that entry; never its absence on disk.
pub fn file_now(states: &FileStates, rows: &dyn RowSource, file: &str) -> String {
    let disk = rows.now(WT, file).hash;
    match states.0.get(file) {
        Some(entry) if disk == ABSENT && entry != ABSENT => entry.clone(),
        _ => disk,
    }
}

/// The hash now of `row` when the procedure adds such rows to a result: a `CLAIM` row's file as `file_now` has it, a
/// `NODE` row's zone code (None for a zone `zones` does not declare). None for any other row.
pub fn claimed_now(states: &FileStates, rows: &dyn RowSource, zones: &[ZoneConfig], row: &Row) -> Option<String> {
    match row.kind.as_str() {
        CLAIM => Some(file_now(states, rows, &row.name)),
        NODE => {
            let zone = zones.iter().find(|zone| format!("zone:{}", zone.name) == row.name)?;
            let paths: Vec<String> = zone.paths.iter().map(|p| p.trim_end_matches('/').to_string()).collect();
            Some(states.code_hash(&paths))
        }
        _ => None,
    }
}
