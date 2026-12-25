use super::predicates::{keys, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn hold_row(store: &dyn RowStore, holder: &str, name: &str, what: &str, id: &str) -> Result<(), DbError> {
    let row = values(&[("holder", holder), ("name", name), ("what", what), ("id", id)], &[]);
    store.upsert("holds", row, &keys(&["holder", "name", "what", "id"])).map(|_| ()).map_err(Db::kit)
}
