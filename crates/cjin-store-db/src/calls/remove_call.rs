use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate::{And, Eq, IsNull}, StorageRow, TypedValue::Null};
use ccsrv_db::{Db, DbError};

pub(super) fn remove_call(store: &dyn RowStore, call: StorageRow) -> Result<(), DbError> {
    let terms = call.values.into_iter().map(|(name, value)| {
        let column = Column::new("calls", name);
        match value {
            Null => IsNull(column),
            _ => Eq(column, value),
        }
    }).collect();
    store.delete("calls", &And(terms)).map(|_| ()).map_err(Db::kit)
}
