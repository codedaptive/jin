use super::{output_of::output_of, predicates::eq};
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{classify_outcome, StoredObservation, StoredOutcome};

pub(super) fn observation_of(store: &dyn RowStore, id: &str) -> Result<Result<Option<StoredObservation>, String>, DbError> {
    let which = eq("observations", "id", id);
    let rows = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(Ok(None)) };
    enum OutputError {
        Database(DbError),
        Damaged(String),
    }
    let outcome = match row.get("outcome") {
        Some(TypedValue::Text(value)) => match classify_outcome(value.clone(), || {
            output_of(store, id).map_err(OutputError::Database)?.map_err(OutputError::Damaged)
        }) {
            Ok(outcome) => outcome,
            Err(OutputError::Damaged(message)) => StoredOutcome::Damaged(message),
            Err(OutputError::Database(error)) => return Err(error),
        },
        _ => StoredOutcome::Damaged("observation_of: the stored outcome is not text".into()),
    };
    Ok(Ok(Some(StoredObservation {
        id: text_of(row, "id"),
        test: text_of(row, "test"),
        key: text_of(row, "key"),
        time: int_of(row, "time"),
        outcome,
    })))
}
