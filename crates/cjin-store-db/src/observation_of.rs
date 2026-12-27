use super::observed::{cleared, newest_time, output_rows, output_text, reason_of};
use super::predicates::eq;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{classify_outcome, StoredObservation, StoredOutcome};

pub(super) fn observation_of(store: &dyn RowStore, id: &str) -> Result<Option<StoredObservation>, DbError> {
    let which = eq("observations", "id", id);
    let rows = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
    let Some(row) = rows.first().filter(|row| !cleared(row)) else { return Ok(None) };
    let outputs = output_rows(store, std::slice::from_ref(row))?;
    let (outcome, reason) = outcome_and_reason(row, output_text(outputs.get(&int_of(row, "serial"))))
        .unwrap_or_else(|why| (StoredOutcome::Damaged(why), None));
    Ok(Some(StoredObservation {
        id: text_of(row, "id"),
        test: text_of(row, "test"),
        key: text_of(row, "key"),
        time: newest_time(row),
        outcome,
        reason,
    }))
}

fn outcome_and_reason(
    row: &StorageRow, output: Result<&str, String>,
) -> Result<(StoredOutcome, Option<cjin_rows::Reason>), String> {
    let Some(TypedValue::Text(outcome)) = row.get("outcome") else { return Err("its outcome cannot be read".into()) };
    let reason = reason_of(row)?;
    let output = output?;
    Ok((classify_outcome(outcome.clone(), &text_of(row, "test"), || Ok::<_, String>([output]))?, reason))
}
