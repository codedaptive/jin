use crate::calls::row_match::row_match;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};

pub(super) fn remove_call(store: &dyn RowStore, call: StorageRow) -> Result<(), DbError> {
    store.delete("calls", &row_match("calls", &call)).map(|_| ()).map_err(Db::kit)
}
