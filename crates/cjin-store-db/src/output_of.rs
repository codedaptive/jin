use super::observed::cleared;
use super::predicates::eq;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{Db, DbError};

pub(super) fn output_of(store: &dyn RowStore, id: &str) -> Result<Result<Option<String>, String>, DbError> {
    let which = eq("outputs", "id", id);
    let rows = store.query("outputs", Some(&which), &[], None, None).map_err(Db::kit)?;
    if let Some(row) = rows.first() {
        return Ok(match row.get("text") {
            Some(TypedValue::Text(text)) => Ok(Some(text.clone())),
            _ => Err("its output cannot be decoded".into()),
        });
    }
    let which = eq("observations", "id", id);
    let observations = store.query("observations", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
    match observations.first() {
        Some(row) if !cleared(row) => Ok(Err("its output cannot be read".into())),
        _ => Ok(Ok(None)),
    }
}

#[cfg(test)]
#[path = "output_of_tests.rs"]
mod tests;
