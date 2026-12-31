use super::newest_calls::newest_calls;
use super::remove_call::remove_call;
use super::predicates::{keys, values};
use super::Database;
use ccsrv_db::persistence_kit::{Column, StoragePredicate, TypedValue};
use ccsrv_db::{int_of, Db};
use cjin_store::KEPT_CALLS;

impl Database {
    pub(super) fn open_call_record(&self, pid: u32, started_ms: i64) -> Result<i64, String> {
        self.write("start_call", |store| {
            let slot = StoragePredicate::Eq(Column::new("call_ids", "slot"), TypedValue::Int(0));
            let counter = store.query("call_ids", Some(&slot), &[], Some(1), None).map_err(Db::kit)?;
            let id = counter.first().map_or(0, |row| int_of(row, "last")) + 1;
            store.upsert("call_ids", values(&[], &[("slot", 0), ("last", id)]), &keys(&["slot"])).map_err(Db::kit)?;
            let calls = newest_calls(store)?;
            let row = values(&[], &[("id", id), ("pid", i64::from(pid)), ("started_ms", started_ms)]);
            store.insert("calls", row).map_err(Db::kit)?;
            if let Some(oldest) = calls.get(KEPT_CALLS - 1) {
                remove_call(store, int_of(oldest, "id"))?;
            }
            Ok(id)
        }).map_err(|e| self.failure("start_call", e))
    }
}
