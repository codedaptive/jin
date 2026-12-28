use super::inputs::{among_ints, CHUNK};
use super::readable_call::TypedRow;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_rows::Row;
use std::collections::{HashMap, HashSet};

pub(super) fn positions_hold(
    store: &dyn RowStore, start: usize, positions: &HashMap<Row, usize>, sets: &HashMap<String, Vec<usize>>,
) -> Result<bool, DbError> {
    let reused: HashSet<_> = sets.values().flatten().copied().filter(|&id| id < start).collect();
    let ids = reused.into_iter().map(i64::try_from).collect::<Result<Vec<_>, _>>()
        .map_err(|e| DbError::Backend(e.to_string()))?;
    for chunk in ids.chunks(CHUNK) {
        let which = among_ints("input_rows", "position", chunk);
        let rows = store.query("input_rows", Some(&which), &[], None, None).map_err(Db::kit)?;
        if rows.len() != chunk.len() {
            return Ok(false);
        }
        for row in rows {
            let (Ok(kind), Ok(name), Ok(hash), Ok(position)) = (
                row.text_in("kind", "kind"), row.text_in("name", "name"),
                row.text_in("hash", "hash"), row.int_in("position", "position"),
            ) else { return Ok(false) };
            let Ok(position) = usize::try_from(position) else { return Ok(false) };
            if positions.get(&Row::new(kind, name, hash)) != Some(&position) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
#[path = "positions_hold_tests.rs"]
mod tests;
