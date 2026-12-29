use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LISTED_AGAIN, NOT_SHOWN};
use crate::observation_reads::feedback_id::feedback_id;
use crate::support::owner_words::owner_words;
use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};
use cjin_store::now_ms;

pub(crate) fn later_time(
    store: &dyn RowStore, source: Option<&str>, target: &str, unread: &mut Vec<Unmet>,
) -> Result<Option<i64>, DbError> {
    let (table, key, columns): (_, _, &[&str]) = match source {
        Some(_) => ("inventory", "key", &["source", "key", "time"]),
        None => ("findings", "id", &["id", "test", "time"]),
    };
    let mut damaged_target = false;
    let mut last = None;
    for row in store.query_projected(table, columns, None, &[], None, None).map_err(Db::kit)? {
        if source.is_some_and(|source| !listed_under(&row, source, unread)) {
            continue;
        }
        match row.int_in("time", "time") {
            Ok(time) => last = last.max(Some(time)),
            Err(reason) => {
                damaged_target |= row.text_in(key, key).is_ok_and(|value| value == target);
                unread.push(match source {
                    Some(source) => {
                        let identity = vec![row.get("source").cloned(), row.get("key").cloned()];
                        unread_stored(table, identity, &owner_words(table, source), LISTED_AGAIN, &reason)
                    }
                    None => {
                        let owner = finding_owner(store, &row)?;
                        unread_stored(table, vec![row.get("id").cloned()], &owner, NOT_SHOWN, &reason)
                    }
                });
            }
        }
    }
    let now = now_ms();
    Ok((!damaged_target).then(|| last.map_or(now, |time| now.max(time.saturating_add(1)))))
}

fn listed_under(row: &StorageRow, source: &str, unread: &mut Vec<Unmet>) -> bool {
    match row.text_in("source", "source") {
        Ok(held) => held == source,
        Err(reason) => {
            let identity = vec![row.get("source").cloned(), row.get("key").cloned()];
            unread.push(unread_stored("inventory", identity, "the store's listings", LISTED_AGAIN, &reason));
            false
        }
    }
}

fn finding_owner(store: &dyn RowStore, row: &StorageRow) -> Result<String, DbError> {
    if let Some(test) = row.text_in("test", "test").ok().filter(|test| !test.is_empty()) {
        return Ok(test.into());
    }
    let fallback = "the store's findings";
    let Ok(id) = row.text_in("id", "id") else { return Ok(fallback.into()) };
    let which = eq("findings", "id", id);
    let rows = store.query_projected("findings", &["kind", "files"], Some(&which), &[], Some(1), None).map_err(Db::kit)?;
    let owner = rows.first().and_then(|feedback| {
        let kind = feedback.text_in("kind", "kind").ok()?;
        let tests = feedback.text_in("files", "tests").ok()?;
        if feedback_id(kind, tests) != id { return None; }
        tests.lines().find(|test| !test.is_empty())
    });
    Ok(owner.unwrap_or(fallback).into())
}

#[cfg(test)]
#[path = "later_time_tests.rs"]
mod tests;
