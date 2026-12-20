use super::output_of::output_of;
use super::predicates::eq;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{stored_outcome_of, StoredObservation};

pub(super) fn observation_of(
    store: &dyn RowStore, id: &str,
) -> Result<Result<Option<StoredObservation>, String>, DbError> {
    let rows = store.query("observations", Some(&eq("observations", "id", id)), &[], None, None).map_err(Db::kit)?;
    let Some(row) = rows.first() else {
        return Ok(Ok(None));
    };
    let Some(TypedValue::Text(outcome)) = row.get("outcome") else {
        return Ok(Err("observation_of: the stored outcome is not text".into()));
    };
    let outcome = match stored_outcome_of(outcome, || match output_of(store, id) {
        Ok(Ok(text)) => Ok(text),
        Ok(Err(message)) => Err(Ok(message)),
        Err(error) => Err(Err(error)),
    }) {
        Ok(outcome) => outcome,
        Err(Ok(message)) => return Ok(Err(message)),
        Err(Err(error)) => return Err(error),
    };
    Ok(Ok(Some(StoredObservation {
        id: text_of(row, "id"),
        test: text_of(row, "test"),
        key: text_of(row, "key"),
        time: int_of(row, "time"),
        outcome,
    })))
}
