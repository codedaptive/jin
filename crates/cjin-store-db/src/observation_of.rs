use super::observed::{cleared, newest_time, output_rows, output_text, reason_of};
use super::predicates::eq;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{classify_outcome, known_outcome, test_kind, RunnerKinds, StoredObservation, StoredOutcome, UNKNOWN_OUTCOME};

pub(super) fn observation_of(store: &dyn RowStore, id: &str, kinds: &RunnerKinds) -> Result<Option<StoredObservation>, DbError> {
    let Some(row) = live_row(store, id)? else { return Ok(None) };
    let outputs = output_rows(store, std::slice::from_ref(&row))?;
    let test = text_of(&row, "test");
    let (outcome, reason) = outcome_and_reason(test_kind(kinds, &test), &row, output_text(outputs.get(&int_of(&row, "serial"))))
        .unwrap_or_else(|why| (StoredOutcome::Damaged(why), None));
    Ok(Some(StoredObservation {
        id: text_of(&row, "id"),
        test,
        key: text_of(&row, "key"),
        time: newest_time(&row),
        outcome,
        reason,
    }))
}

pub(super) fn live_row(store: &dyn RowStore, id: &str) -> Result<Option<StorageRow>, DbError> {
    let which = eq("observations", "id", id);
    let rows = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
    Ok(rows.into_iter().next().filter(|row| !cleared(row)))
}

fn outcome_and_reason(
    kind: Option<&str>, row: &StorageRow, output: Result<&str, String>,
) -> Result<(StoredOutcome, Option<cjin_rows::Reason>), String> {
    let Some(TypedValue::Text(outcome)) = row.get("outcome") else { return Err("its outcome cannot be read".into()) };
    if !known_outcome(outcome) { return Err(UNKNOWN_OUTCOME.into()); }
    let reason = reason_of(row)?;
    let output = output?;
    Ok((classify_outcome(kind, outcome.clone(), &text_of(row, "test"), || Ok::<_, String>([output]))?, reason))
}
