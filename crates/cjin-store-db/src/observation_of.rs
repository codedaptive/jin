use super::{output_of::output_of, predicates::eq};
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{classify_outcome, StoredObservation, StoredOutcome};

pub(super) fn observation_of(store: &dyn RowStore, id: &str) -> Result<Option<StoredObservation>, DbError> {
    let which = eq("observations", "id", id);
    let rows = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(None) };
    let outcome = match row.get("outcome") {
        Some(TypedValue::Text(value)) if value == "error" => match output_of(store, id)? {
            Err(message) => StoredOutcome::Damaged(message),
            Ok(_) => StoredOutcome::Result(value.clone()),
        },
        Some(TypedValue::Text(value)) => classify_outcome(value.clone(), || Ok::<_, DbError>(None::<String>))?,
        _ => StoredOutcome::Damaged("observation_of: the stored outcome is not text".into()),
    };
    Ok(Some(StoredObservation {
        id: text_of(row, "id"),
        test: text_of(row, "test"),
        key: text_of(row, "key"),
        time: int_of(row, "time"),
        outcome,
    }))
}
