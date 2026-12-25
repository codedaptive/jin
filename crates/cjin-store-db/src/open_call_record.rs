use super::newest_calls::newest_calls;
use super::predicates::{keys, values};
use super::remove_call::remove_call;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{int_of, Db, DbError};
use cjin_store::{known_commit, CallStart, KEPT_CALLS};

pub(super) fn open_call_record(store: &dyn RowStore, start: &CallStart, now: &str) -> Result<i64, DbError> {
    let slot = StoragePredicate::Eq(Column::new("call_ids", "slot"), TypedValue::Int(0));
    let counter = store.query("call_ids", Some(&slot), &[], Some(1), None).map_err(Db::kit)?;
    let id = counter.first().map_or(0, |row| int_of(row, "last")) + 1;
    store.upsert("call_ids", values(&[], &[("slot", 0), ("last", id)]), &keys(&["slot"])).map_err(Db::kit)?;
    let folder = start.folder.to_string_lossy();
    let mut text = vec![("folder", folder.as_ref()), ("kind", start.kind.name()), ("last_write", now)];
    text.extend(known_commit(start.commit.as_deref()).map(|commit| ("head", commit)));
    let row = values(&text, &[("id", id), ("pid", i64::from(start.pid)), ("started_ms", start.started_ms)]);
    store.insert("calls", row).map_err(Db::kit)?;
    for older in newest_calls(store)?.iter().skip(KEPT_CALLS) {
        remove_call(store, int_of(older, "id"))?;
    }
    Ok(id)
}
