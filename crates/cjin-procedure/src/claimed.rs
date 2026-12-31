//! What a row the procedure adds to a result stands for now (rulings 8 and 32).
use cjin_cases::ZoneConfig;
use cjin_repo::FileStates;
use cjin_rows::{Row, RowSource, ABSENT, CLAIM, NODE, STAT, WT};

pub fn file_now(states: &FileStates, rows: &dyn RowSource, file: &str) -> String {
    file_state(states, file, rows.now(WT, file).hash)
}

pub(crate) fn file_checked(states: &FileStates, rows: &dyn RowSource, file: &str) -> String {
    file_state(states, file, rows.checked_now(WT, file))
}

fn file_state(states: &FileStates, file: &str, disk: String) -> String {
    match states.0.get(file) {
        Some(entry) if disk == ABSENT && entry != ABSENT => entry.clone(),
        _ => disk,
    }
}

/// What a stored worktree, existence or claim row holds now: a lock or toolchain file keeps its stored hash, unless
/// `jin.toml` declares it outside (`RowSource::current`), as for any row, absent included, so one that appears in the
/// index since changes nothing; a file a sparse checkout leaves out is its
/// index entry, and it exists (a file; a folder holding such a file is a folder); a claim is `file_now`. Any other
/// row is `RowSource::current`.
pub fn row_now(states: &FileStates, rows: &dyn RowSource, row: &Row) -> String {
    let now = || rows.current(row);
    if cjin_rows::settled(row) && now() == row.hash {
        return row.hash.clone();
    }
    match row.kind.as_str() {
        CLAIM => file_now(states, rows, &row.name),
        WT => match (now(), states.0.get(&row.name)) {
            (disk, Some(entry)) if disk == ABSENT && entry != ABSENT => entry.clone(),
            (disk, _) => disk,
        },
        STAT => {
            let disk = now();
            if disk != ABSENT {
                return disk;
            }
            let indexed = |path: &str| states.0.get(path).is_some_and(|entry| entry != ABSENT);
            let folder = format!("{}/", row.name);
            if indexed(&row.name) {
                "f".into()
            } else if states.0.range(folder.clone()..).take_while(|(p, _)| p.starts_with(&folder)).any(|(p, _)| indexed(p)) {
                "d".into()
            } else {
                disk
            }
        }
        _ => now(),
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

/// Whether `rows`, a stored registration, recorded `claim`: a zone's code as the claim has it, or the claimed file at
/// the claim's content, as Ting's claim or as a read the tracer saw. A file it never recorded does not answer.
pub fn recorded(rows: &[Row], claim: &Row) -> bool {
    if claim.kind == NODE {
        return rows.contains(claim);
    }
    rows.iter().any(|r| (r.kind == CLAIM || r.kind == WT) && r.name == claim.name && r.hash == claim.hash)
}
