use super::among_ints::among_ints;
use super::chunk::CHUNK;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, Db, DbError};
use std::collections::HashSet;

pub(crate) fn missing_positions(store: &dyn RowStore, positions: HashSet<usize>) -> Result<HashSet<usize>, DbError> {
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

#[cfg(test)]
#[path = "missing_positions_tests.rs"]
mod tests;
