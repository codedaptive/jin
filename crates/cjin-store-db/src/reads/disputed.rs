use crate::observed::{cleared, output_rows, output_text, stored_result};
use crate::support::predicates::eq;
use super::standing::standing;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, MISSING};
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};
use cjin_store::{classify_outcome, flag_unknown, test_kind, PendingRuns, Receipt, RunnerKinds, StoredOutcome, REFUSED_RECEIPT};

pub(super) fn disputed(
    store: &dyn RowStore, receipt: &Receipt, kinds: &RunnerKinds, unread: &mut Vec<Unmet>,
) -> Result<Option<String>, DbError> {
    for held in &receipt.tests {
        if let Some(reason) = result_dispute(store, &held.test, &held.result, kinds, unread)? {
            return Ok(Some(reason));
        }
    }
    for child in &receipt.children {
        let which = standing(store, "receipts", "id", eq("receipts", "id", child), unread)?;
        if store.count("receipts", Some(&which)).map_err(Db::kit)? == 0 {
            return Ok(Some(format!("{REFUSED_RECEIPT}the receipt below it, {}, no longer holds.", &child[..child.len().min(12)])));
        }
    }
    Ok(None)
}

fn result_dispute(
    store: &dyn RowStore, test: &str, result: &str, kinds: &RunnerKinds, unread: &mut Vec<Unmet>,
) -> Result<Option<String>, DbError> {
    let which = eq("observations", "id", result);
    let found = store.query("observations", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
    let staged = PendingRuns::is_staged_id(result);
    let missing = || format!("{REFUSED_RECEIPT}{test} has no settled result.");
    let Some(held) = found.first() else { return Ok(staged.then(missing)) };
    if staged && (cleared(held) || held.text_in("test", "test") != Ok(test)) {
        return Ok(Some(missing()));
    }
    let key = match held.text_in("key", "key") {
        Ok(key) => key,
        Err(reason) => {
            unread.push(unread_stored("observations", vec![held.get("id").cloned()], test, MISSING, &reason));
            return Ok(staged.then(missing));
        }
    };
    Ok(did_not_pass_beside(store, test, key, kinds, unread)?.then(|| {
        format!("{REFUSED_RECEIPT}{test} is disputed: a run of the same code did not pass.")
    }))
}

fn did_not_pass_beside(
    store: &dyn RowStore, test: &str, key: &str, kinds: &RunnerKinds, unread: &mut Vec<Unmet>,
) -> Result<bool, DbError> {
    let mut beside = runs_beside(store, test, key)?;
    beside.retain(|run| !cleared(run) && readable_non_pass(run, test, key, unread));
    let outputs = output_rows(store, &beside)?;
    let kind = test_kind(kinds, test);
    for run in &beside {
        let (Ok(outcome), Ok(serial)) = (run.text_in("outcome", "outcome"), run.int_in("serial", "serial")) else { continue };
        let output = outputs.get(&serial);
        if flag_unknown(&stored_result(run, serial, None, output, None)) {
            continue;
        }
        let Ok(output) = output_text(output) else { continue };
        if classify_outcome(kind, outcome.to_owned(), test, || Ok::<_, DbError>([output]))? != StoredOutcome::Skip {
            return Ok(true);
        }
    }
    Ok(false)
}

fn runs_beside(store: &dyn RowStore, test: &str, key: &str) -> Result<Vec<StorageRow>, DbError> {
    let which = eq("observations", "test", test);
    let mut runs = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
    let which = eq("observations", "key", key);
    let same_key = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
    runs.extend(same_key.into_iter().filter(|run| run.text_in("test", "test").is_err()));
    Ok(runs)
}

fn readable_non_pass(run: &StorageRow, test: &str, key: &str, unread: &mut Vec<Unmet>) -> bool {
    let outcome = run.text_in("outcome", "outcome");
    let held_key = run.text_in("key", "key");
    if outcome == Ok("pass") || held_key.as_ref().is_ok_and(|held| *held != key) {
        return false;
    }
    let damage = [run.text_in("test", "test").err(), held_key.err(), outcome.err(), run.int_in("serial", "serial").err()];
    let reason = damage.into_iter().flatten().collect::<Vec<_>>().join("; ");
    if reason.is_empty() {
        return true;
    }
    unread.push(unread_stored("observations", vec![run.get("id").cloned()], test, MISSING, &reason));
    false
}
