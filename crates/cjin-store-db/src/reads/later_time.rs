use super::next_time::next_time;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LISTED_AGAIN};
use crate::support::owner_words::owner_words;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};

pub(crate) fn later_time(
    store: &dyn RowStore, source: &str, target: &str, unread: &mut Vec<Unmet>,
) -> Result<Option<i64>, DbError> {
    let table = "inventory";
    let mut damaged_target = false;
    let mut last = None;
    for row in store.query_projected(table, &["source", "key", "time"], None, &[], None, None).map_err(Db::kit)? {
        if !listed_under(&row, source, target, &mut damaged_target, unread) {
            continue;
        }
        match row.int_in("time", "time") {
            Ok(time) => last = last.max(Some(time)),
            Err(reason) => {
                damaged_target |= row.text_in("key", "key").is_ok_and(|value| value == target);
                let identity = vec![row.get("source").cloned(), row.get("key").cloned()];
                unread.push(unread_stored(table, identity, &owner_words(table, source), LISTED_AGAIN, &reason));
            }
        }
    }
    Ok((!damaged_target).then(|| next_time(last)))
}

fn listed_under(
    row: &StorageRow, source: &str, target: &str, damaged_target: &mut bool, unread: &mut Vec<Unmet>,
) -> bool {
    match row.text_in("source", "source") {
        Ok(held) => held == source,
        Err(reason) => {
            if row.text_in("key", "key").is_ok_and(|key| key == target) {
                *damaged_target = true;
                let identity = vec![row.get("source").cloned(), row.get("key").cloned()];
                unread.push(unread_stored("inventory", identity, "the store's listings", LISTED_AGAIN, &reason));
            }
            false
        }
    }
}

#[cfg(test)]
#[path = "later_time_tests.rs"]
mod tests;
