use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};

pub(super) fn remove_call(store: &dyn RowStore, id: i64) -> Result<(), DbError> {
    let which = StoragePredicate::Eq(Column::new("calls", "id"), TypedValue::Int(id));
    store.delete("calls", &which).map(|_| ()).map_err(Db::kit)
}
