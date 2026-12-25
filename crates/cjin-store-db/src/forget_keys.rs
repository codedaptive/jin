use super::observed::cleared;
use super::predicates::{all_eq, eq, values};
use super::Database;
use super::set_cache::SetCache;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::Forgetting;

impl Database {
    pub(super) fn forget_keys(
        &self, store: &dyn RowStore, test: &str, keys: &[String], forgetting: &Forgetting,
    ) -> Result<usize, DbError> {
        let lost = if forgetting.leaves_unread() {
            self.registrations_where(store, test, &mut SetCache::default())?
                .unreadable_inputs.remove(test).unwrap_or_default()
        } else {
            Default::default()
        };
        let mut count = 0;
        for key in keys {
            let which = all_eq("observations", &[("test", test), ("key", key)]);
            let mut rows = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
            if forgetting.leaves_unread() {
                rows = self.rows_to_clear(store, lost.contains(key), rows)?;
            }
            count += mark_rows(store, rows, forgetting)?;
        }
        Ok(count)
    }
}

fn mark_rows(store: &dyn RowStore, rows: Vec<StorageRow>, forgetting: &Forgetting) -> Result<usize, DbError> {
    let mut count = 0;
    for row in rows {
        let id = text_of(&row, "id");
        if cleared(&row) || !forgetting.forgets(&id, &text_of(&row, "outcome")) {
            continue;
        }
        count += store.update("observations", values(&[], &[("forgotten", 1)]), &eq("observations", "id", &id))
            .map_err(Db::kit)?;
    }
    Ok(count)
}

#[cfg(test)]
#[path = "forget_keys_tests.rs"]
mod tests;
