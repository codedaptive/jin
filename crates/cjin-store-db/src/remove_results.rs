use super::inputs::{among, among_ints, CHUNK};
use super::predicates::eq;
use super::walk::Tally;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::{int_of, Db, DbError};
use cjin_store::StoredResult;
use std::collections::BTreeSet;

pub(super) fn remove_results(
    store: &dyn RowStore, results: &[StoredResult], text_ids: &BTreeSet<i64>, removed: &BTreeSet<i64>, tally: &mut Tally,
) -> Result<(), DbError> {
    let serials: Vec<_> = removed.iter().copied().collect();
    for chunk in serials.chunks(CHUNK) {
        for (table, count) in [("observations", &mut tally.results), ("outputs", &mut tally.outputs)] {
            let deleted = store.delete(table, &among_ints(table, "serial", chunk)).map_err(Db::kit)?;
            *count += u64::try_from(deleted).map_err(|e| DbError::Backend(e.to_string()))?;
        }
    }
    let (gone, kept): (Vec<_>, Vec<_>) = results.iter().partition(|result| removed.contains(&result.serial));
    let kept: BTreeSet<_> = kept.iter().map(|result| result.id.as_str()).collect();
    let ids: Vec<_> = gone.iter().filter(|result| text_ids.contains(&result.serial))
        .map(|result| result.id.as_str()).filter(|id| !kept.contains(id)).collect();
    let mut holds = Vec::new();
    for chunk in ids.chunks(CHUNK) {
        let which = StoragePredicate::And(vec![eq("holds", "what", "result"), among("holds", "id", chunk)]);
        let rows = store.query_projected("holds", &["serial"], Some(&which), &[], None, None).map_err(Db::kit)?;
        holds.extend(rows.iter().map(|row| int_of(row, "serial")));
    }
    for chunk in holds.chunks(CHUNK) {
        store.delete("holds", &among_ints("holds", "serial", chunk)).map_err(Db::kit)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "remove_results_tests.rs"]
mod tests;
