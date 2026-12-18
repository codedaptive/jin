use crate::code_zones::code_zones;
use cjin_cases::JinConfig;
use cjin_repo::FileStates;
use cjin_rows::{Row, RowSource, ABSENT, CLAIM, NODE, STAT, WT};

/// What `file` holds now, as a worktree row's state: its bytes on disk, or, for a file a sparse checkout leaves out
/// (`states` has its index entry), that entry; never its absence on disk.
pub fn file_now(states: &FileStates, rows: &dyn RowSource, file: &str) -> String {
    let disk = rows.now(WT, file).hash;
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

pub fn claimed_now(states: &FileStates, rows: &dyn RowSource, config: &JinConfig, row: &Row) -> Option<String> {
    match row.kind.as_str() {
        CLAIM => Some(file_now(states, rows, &row.name)),
        NODE => {
            let mut shared = Vec::new();
            let mut zones = std::collections::BTreeMap::new();
            for zone in &config.zones {
                let id = format!("zone:{}", zone.name);
                if config.is_shared(&zone.name) {
                    shared.push(id.clone());
                }
                zones.insert(id, &zone.paths);
            }
            shared.sort();
            let mut paths = Vec::new();
            for id in code_zones(&row.name, &shared) {
                paths.extend(zones.get(&id)?.iter().map(|p| p.trim_end_matches('/').to_string()));
            }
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
