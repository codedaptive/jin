use super::newest_calls::newest_calls;
use super::predicates::{eq, keys, values};
use super::readable_call::TypedRow;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate::{And, Eq, IsNull}, TypedValue::{Int, Null}};
use ccsrv_db::{Db, DbError};
use cjin_store::{known_commit, CallStart, KEPT_CALLS};

pub(super) fn open_call_record(store: &dyn RowStore, start: &CallStart, now: &str) -> Result<i64, DbError> {
    let slot = Eq(Column::new("call_ids", "slot"), Int(0));
    let counter = store.query("call_ids", Some(&slot), &[], Some(1), None).map_err(Db::kit)?;
    let last = match counter.first().and_then(|row| row.int_in("last", "last call id").ok()) {
        Some(last) => last,
        None => highest_call_id(store)?,
    };
    let id = last.checked_add(1).ok_or_else(|| DbError::Backend("no call id remains".into()))?;
    store.upsert("call_ids", values(&[], &[("slot", 0), ("last", id)]), &keys(&["slot"])).map_err(Db::kit)?;
    let folder = start.folder.to_string_lossy();
    let mut text = vec![("folder", folder.as_ref()), ("kind", start.kind.name()), ("last_write", now)];
    text.extend(known_commit(start.commit.as_deref()).map(|commit| ("head", commit)));
    let row = values(&text, &[("id", id), ("pid", i64::from(start.pid)), ("started_ms", start.started_ms)]);
    store.insert("calls", row).map_err(Db::kit)?;
    for older in newest_calls(store)?.into_iter().skip(KEPT_CALLS) {
        let terms = older.values.into_iter().map(|(name, value)| {
            let column = Column::new("calls", name);
            match value {
                Null => IsNull(column),
                _ => Eq(column, value),
            }
        }).collect();
        store.delete("calls", &And(terms)).map_err(Db::kit)?;
    }
    Ok(id)
}

fn highest_call_id(store: &dyn RowStore) -> Result<i64, DbError> {
    let calls = store.query_projected("calls", &["id"], None, &[], None, None).map_err(Db::kit)?;
    let which = eq("holds", "holder", "call");
    let holds = store.query_projected("holds", &["name"], Some(&which), &[], None, None).map_err(Db::kit)?;
    Ok(calls.iter().filter_map(|row| row.int_in("id", "id").ok())
        .chain(holds.iter().filter_map(|row| row.text_in("name", "call").ok()?.parse::<i64>().ok()))
        .max().unwrap_or(0))
}
