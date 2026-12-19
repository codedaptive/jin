use super::predicates::eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};

pub(super) fn output_of(store: &dyn RowStore, id: &str) -> Result<Option<String>, DbError> {
    let which = eq("outputs", "id", id);
    let rows = store.query("outputs", Some(&which), &[], None, None).map_err(Db::kit)?;
    Ok(rows.first().map(|row| text_of(row, "text")))
}
