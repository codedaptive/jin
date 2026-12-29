use crate::calls::readable_call::TypedRow;
use crate::calls::row_match::row_match;
use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS, NOT_SHOWN, PRUNE_REMOVED};
use crate::observation_reads::feedback_id::feedback_id;
use crate::reads::decode_rows::decode_rows;
use crate::support::among::among;
use crate::support::chunk::CHUNK;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_store::{history_cutoff, KEPT_CALLS};

pub(super) fn sweep_history(
    store: &dyn RowStore, _after: &[String], started: Option<i64>, unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    let id = Column::new("invocations", "id");
    let order = [OrderClause::descending(id.clone())];
    let calls = store.query_projected("invocations", &["id"], None, &order, Some(KEPT_CALLS), None).map_err(Db::kit)?;
    let oldest = match calls.last() {
        None => None,
        Some(row) => match invocation_start(row) {
            Ok((first, ms)) => {
                store.delete("invocations", &StoragePredicate::Lt(id, TypedValue::Text(first.into()))).map_err(Db::kit)?;
                Some(ms)
            }
            Err(reason) => {
                unread.push(unread_stored("invocations", vec![row.get("id").cloned()], "the store's calls", LEFT_AS_IT_IS, &reason));
                None
            }
        },
    };
    if let Some(cutoff) = history_cutoff(oldest, started) {
        sweep_findings(store, cutoff, unread)?;
    }
    Ok(None)
}

fn invocation_start(row: &StorageRow) -> Result<(&str, i64), String> {
    let id = row.text_in("id", "id")?;
    id.split_once('-')
        .and_then(|(time, _)| u128::from_str_radix(time, 16).ok())
        .and_then(|nanos| i64::try_from(nanos / 1_000_000).ok())
        .map(|ms| (id, ms))
        .ok_or_else(|| "its id cannot be parsed".to_owned())
}

fn sweep_findings(store: &dyn RowStore, cutoff: i64, unread: &mut Vec<Unmet>) -> Result<(), DbError> {
    let rows = store.query("findings", None, &[], None, None).map_err(Db::kit)?;
    let mut events = Vec::new();
    for row in &rows {
        let id = row.text_in("id", "id");
        let time = row.number_in("time", "time");
        let event = match &id {
            Ok(key) => key.contains('-'),
            Err(_) => true,
        };
        let expired = event && matches!(time, Ok(ms) if ms < cutoff);
        name_damaged_finding(row, &id, time.err(), expired, unread);
        if !expired { continue; }
        match id {
            Ok(key) => events.push(key),
            Err(_) => { store.delete("findings", &row_match("findings", row)).map_err(Db::kit)?; }
        }
    }
    for ids in events.chunks(CHUNK) {
        store.delete("findings", &among("findings", "id", ids)).map_err(Db::kit)?;
    }
    Ok(())
}

fn name_damaged_finding(
    row: &StorageRow, id: &Result<&str, String>, time_error: Option<String>, expired: bool, unread: &mut Vec<Unmet>,
) {
    let kind = row.text_in("kind", "kind");
    let test = row.text_in("test", "test");
    let files = row.text_in("files", "files");
    let inputs = match (&kind, &test, &files) {
        (Ok("pending"), Ok(test), Ok(files)) if !test.is_empty() => {
            decode_rows(files).err().map(|_| "its files cannot be parsed".to_owned())
        }
        _ => None,
    };
    let reasons = [id.as_ref().err(), kind.as_ref().err(), test.as_ref().err(), files.as_ref().err()];
    let reason = reasons.into_iter().flatten().cloned()
        .chain(row.text_in("message", "message").err()).chain(time_error).chain(inputs).collect::<Vec<_>>();
    if reason.is_empty() { return; }
    let owner = match (test, id, kind, files) {
        (Ok(test), _, _, _) if !test.is_empty() => Some(test),
        (_, Ok(key), Ok(kind), Ok(tests)) if feedback_id(kind, tests) == *key => tests.lines().find(|s| !s.is_empty()),
        _ => None,
    }.unwrap_or("the store's findings");
    let meaning = if expired { PRUNE_REMOVED } else { NOT_SHOWN };
    unread.push(unread_stored("findings", vec![row.get("id").cloned()], owner, meaning, &reason.join("; ")));
}

#[cfg(test)]
#[path = "sweep_history_tests.rs"]
mod tests;
