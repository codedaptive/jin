use super::predicates::eq;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{Db, DbError};

pub(super) fn outcome_of(store: &dyn RowStore, id: &str) -> Result<Result<Option<String>, String>, DbError> {
    let rows = store.query("observations", Some(&eq("observations", "id", id)), &[], None, None).map_err(Db::kit)?;
    let Some(row) = rows.first() else {
        return Ok(Ok(None));
    };
    Ok(match row.get("outcome") {
        Some(TypedValue::Text(text)) => Ok(Some(text.clone())),
        _ => Err("outcome_of: the stored outcome is not text".into()),
    })
}
