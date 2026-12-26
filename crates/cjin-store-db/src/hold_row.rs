use super::next_serial::next_serial;
use super::predicates::{all_eq, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn hold_row(store: &dyn RowStore, holder: &str, name: &str, what: &str, id: &str) -> Result<(), DbError> {
    let item = [("holder", holder), ("name", name), ("what", what), ("id", id)];
    let found = store.query("holds", Some(&all_eq("holds", &item)), &[], Some(1), None).map_err(Db::kit)?;
    if !found.is_empty() {
        return Ok(());
    }
    let serial = next_serial(store, &["holds"])?;
    store.insert("holds", values(&item, &[("serial", serial)])).map(|_| ()).map_err(Db::kit)
}
