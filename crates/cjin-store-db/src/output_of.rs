use super::predicates::eq;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{Db, DbError};

pub(super) fn output_of(store: &dyn RowStore, id: &str) -> Result<Result<Option<String>, String>, DbError> {
    let which = eq("outputs", "id", id);
    let rows = store.query("outputs", Some(&which), &[], None, None).map_err(Db::kit)?;
    if let Some(row) = rows.first() {
        return Ok(match row.get("text") {
            Some(TypedValue::Text(text)) => Ok(Some(text.clone())),
            _ => Err("output_for: the stored output is not text".into()),
        });
    }
    let which = eq("observations", "id", id);
    if store.count("observations", Some(&which)).map_err(Db::kit)? == 0 {
        return Ok(Ok(None));
    }
    Ok(Err("output_for: the observation has no output row".into()))
}
