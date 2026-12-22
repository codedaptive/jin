use super::inputs::{among, among_ints, CHUNK};
use super::legacy_len::LegacyLen;
use super::members_of::members_of;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use std::collections::HashSet;

pub(super) fn usable_sets(store: &dyn RowStore, digests: &[&str], legacy: Option<&mut LegacyLen>) -> Result<HashSet<String>, DbError> {
    let mut sets = Vec::new();
    let mut positions = HashSet::new();
    for chunk in digests.chunks(CHUNK) {
        let which = among("input_sets", "digest", chunk);
        let rows = store.query_projected("input_sets", &["digest", "members"], Some(&which), &[], None, None)
            .map_err(Db::kit)?;
        for row in rows {
            let digest = text_of(&row, "digest");
            if let Some(members) = members_of(&digest, &text_of(&row, "members")) {
                positions.extend(members.iter().copied());
                sets.push((digest, members));
            }
        }
    }
    if sets.is_empty() {
        return Ok(HashSet::new());
    }
    let missing = match legacy {
        Some(legacy) => {
            let len = legacy.of(store)?;
            positions.into_iter().filter(|&p| p >= len).collect()
        }
        None => missing_positions(store, positions)?,
    };
    Ok(sets.into_iter().filter(|(_, members)| members.iter().all(|p| !missing.contains(p)))
        .map(|(digest, _)| digest).collect())
}

fn missing_positions(store: &dyn RowStore, positions: HashSet<usize>) -> Result<HashSet<usize>, DbError> {
    let mut missing = HashSet::new();
    let mut ids = Vec::with_capacity(positions.len());
    for position in positions {
        match i64::try_from(position) {
            Ok(id) => ids.push(id),
            Err(_) => { missing.insert(position); }
        }
    }
    for chunk in ids.chunks(CHUNK) {
        let which = among_ints("input_rows", "position", chunk);
        if store.count("input_rows", Some(&which)).map_err(Db::kit)? == chunk.len() {
            continue;
        }
        let rows = store.query_projected("input_rows", &["position"], Some(&which), &[], None, None)
            .map_err(Db::kit)?;
        let present: HashSet<_> = rows.iter().map(|row| int_of(row, "position")).collect();
        missing.extend(chunk.iter().filter(|id| !present.contains(*id)).filter_map(|&id| usize::try_from(id).ok()));
    }
    Ok(missing)
}
