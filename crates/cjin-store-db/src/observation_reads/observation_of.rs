use super::live_row::live_row;
use crate::calls::readable_call::TypedRow;
use crate::observed::{newest_time, output_rows, output_text, reason_of};
use crate::support::output_of::output_of;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue};
use ccsrv_db::{text_of, DbError};
use cjin_store::{classify_outcome, known_outcome, test_kind, RunnerKinds, StoredObservation, StoredOutcome, UNKNOWN_OUTCOME};

pub(super) fn observation_of(store: &dyn RowStore, id: &str, kinds: &RunnerKinds) -> Result<Option<StoredObservation>, DbError> {
    let Some(row) = live_row(store, id)? else { return Ok(None) };
    let outputs = output_rows(store, std::slice::from_ref(&row))?;
    let test = row.text_in("test", "test");
    let name = test.as_deref().unwrap_or_default().to_owned();
    let (outcome, reason) = outcome_and_reason(kinds, test, &row, output_text(output_of(&row, &outputs)))
        .unwrap_or_else(|why| (StoredOutcome::Damaged(why), None));
    Ok(Some(StoredObservation {
        id: text_of(&row, "id"),
        test: name,
        key: text_of(&row, "key"),
        time: newest_time(&row),
        outcome,
        reason,
    }))
}

fn outcome_and_reason(
    kinds: &RunnerKinds, test: Result<&str, String>, row: &StorageRow, output: Result<&str, String>,
) -> Result<(StoredOutcome, Option<cjin_rows::Reason>), String> {
    let outcome = match row.get("outcome") {
        Some(TypedValue::Text(value)) if known_outcome(value) => Ok(value),
        Some(TypedValue::Text(_)) => Err(UNKNOWN_OUTCOME.into()),
        _ => Err("its outcome cannot be read".into()),
    };
    match (test, outcome, reason_of(row), crate::observed::duration_of(row), output) {
        (Ok(test), Ok(outcome), Ok(reason), Ok(_), Ok(output)) => {
            Ok((classify_outcome(test_kind(kinds, test), outcome.clone(), test, || Ok::<_, String>([output]))?, reason))
        }
        (test, outcome, reason, duration, output) => Err([test.err(), outcome.err(), reason.err(), duration.err(), output.err()]
            .into_iter().flatten().collect::<Vec<_>>().join("; ")),
    }
}

#[cfg(test)]
#[path = "observation_of_tests.rs"]
mod tests;
