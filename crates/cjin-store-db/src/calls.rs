use super::{values, Database, CALLS};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, StorageRow, TypedValue};
use ccsrv_db::{int_of, Db, DbError};
use cjin_store::{OpenCall, KEPT_CALLS};

fn newest(store: &dyn RowStore) -> Result<Vec<StorageRow>, DbError> {
    let order = [OrderClause::descending(Column::new("calls", "id"))];
    store.query("calls", None, &order, Some(KEPT_CALLS), None).map_err(Db::kit)
}

fn remove(store: &dyn RowStore, id: i64) -> Result<(), DbError> {
    let which = StoragePredicate::Eq(Column::new("calls", "id"), TypedValue::Int(id));
    store.delete("calls", &which).map(|_| ()).map_err(Db::kit)
}

impl Database {
    pub(super) fn open_call_record(&self, pid: u32, started_ms: i64) -> Result<i64, String> {
        self.write("start_call", |store| {
            let calls = newest(store)?;
            let id = calls.first().map_or(0, |row| int_of(row, "id")) + 1;
            let row = values(&[], &[("id", id), ("pid", i64::from(pid)), ("started_ms", started_ms)]);
            store.insert("calls", row).map_err(Db::kit)?;
            if let Some(oldest) = calls.get(KEPT_CALLS - 1) {
                remove(store, int_of(oldest, "id"))?;
            }
            Ok(id)
        }).map_err(|e| self.failure("start_call", e))
    }

    pub(super) fn close_call_record(&self, id: i64) -> Result<(), String> {
        self.write("close_call", |store| remove(store, id)).map_err(|e| self.failure("close_call", e))
    }

    pub(super) fn unclosed_call_records(&self) -> Result<Vec<OpenCall>, String> {
        self.read("unclosed_calls", |store| {
            if self.1 < CALLS {
                return Ok(Vec::new());
            }
            newest(store)?.iter().map(|row| {
                Ok(OpenCall {
                    id: int_of(row, "id"),
                    pid: u32::try_from(int_of(row, "pid")).map_err(|e| DbError::Backend(e.to_string()))?,
                    started_ms: int_of(row, "started_ms"),
                })
            }).collect()
        }).map_err(|e| self.failure("unclosed_calls", e))
    }
}
