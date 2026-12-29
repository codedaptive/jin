use crate::calls::readable_call::TypedRow;
use crate::calls::row_match::row_match;
use crate::calls::unmet::{unread_stored, Unmet, PRUNE_REMOVED};
use crate::reads::decode_rows::decode_rows;
use crate::support::predicates::all_eq;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate, StorageRow};
use ccsrv_db::{Db, DbError};

pub(super) fn sweep_builds(
    store: &dyn RowStore, cutoff: &str, unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    for row in store.query("crate_builds", None, &[], None, None).map_err(Db::kit)? {
        if let Some(which) = removable_build(&row, cutoff, unread) {
            store.delete("crate_builds", &which).map_err(Db::kit)?;
        }
    }
    Ok(None)
}

fn removable_build(row: &StorageRow, cutoff: &str, unread: &mut Vec<Unmet>) -> Option<StoragePredicate> {
    let unit = row.text_in("unit", "unit");
    let artifact = row.text_in("artifact", "artifact");
    let time = row.text_in("time", "time");
    let reads = row.text_in("reads", "rows").and_then(|text| {
        decode_rows(text).map_err(|_| "its rows cannot be decoded".to_owned())
    });
    if let (Ok(unit), Ok(artifact), Ok(time), Ok(_)) = (&unit, &artifact, &time, &reads) {
        return (*time < cutoff).then(|| all_eq("crate_builds", &[("unit", unit), ("artifact", artifact)]));
    }
    let name = match &unit {
        Ok(unit) => format!("the build of {unit}"),
        Err(_) => "the store's builds".into(),
    };
    let key = vec![row.get("unit").cloned(), row.get("artifact").cloned()];
    let reasons = [unit.err(), artifact.err(), reads.err(), time.err()].into_iter().flatten().collect::<Vec<_>>();
    unread.push(unread_stored("crate_builds", key, &name, PRUNE_REMOVED, &reasons.join("; ")));
    Some(row_match("crate_builds", row))
}
