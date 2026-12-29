use crate::support::among_ints::among_ints;
use crate::observed::{cleared, decode, output_rows, sets_of};
use crate::support::predicates::{all_eq, values};
use crate::Database;
use crate::support::set_cache::SetCache;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use crate::calls::readable_call::TypedRow;
use ccsrv_db::{Db, DbError};
use cjin_store::Forgetting;

impl Database {
    pub(super) fn forget_keys(
        &self, store: &dyn RowStore, test: &str, keys: &[String], forgetting: &Forgetting,
    ) -> Result<usize, DbError> {
        let rows_of = |key: &str| {
            let which = all_eq("observations", &[("test", test), ("key", key)]);
            store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)
        };
        if forgetting.leaves_unread() {
            let lost = self.registrations_where(store, test, &mut SetCache::default())?
                .unreadable_inputs.remove(test).unwrap_or_default();
            return mark_rows(store, &self.rows_to_clear(store, test, keys.iter()
                .map(|key| Ok((lost.contains(key), rows_of(key)?)))
                .collect::<Result<_, DbError>>()?)?, forgetting);
        }
        let mut count = 0;
        for key in keys {
            count += mark_rows(store, &rows_of(key)?, forgetting)?;
        }
        Ok(count)
    }
}

pub(super) fn mark_rows(store: &dyn RowStore, rows: &[StorageRow], forgetting: &Forgetting) -> Result<usize, DbError> {
    let sets = sets_of(store, rows)?;
    let outputs = output_rows(store, rows)?;
    let mut count = 0;
    for row in rows {
        let Ok(serial) = row.int_in("serial", "serial") else { continue };
        if cleared(row) { continue }
        let record = decode(row, Some(&sets), outputs.get(&serial)).ok();
        let outcome = record.as_ref().map(|record| record.outcome.as_str());
        let forget = match row.text_in("id", "id") {
            Ok(id) => forgetting.forgets(id, outcome),
            Err(_) => forgetting.forgets_unkept(outcome),
        };
        if !forget { continue }
        let which = among_ints("observations", "serial", &[serial]);
        count += store.update("observations", values(&[], &[("forgotten", 1)]), &which).map_err(Db::kit)?;
    }
    Ok(count)
}

#[cfg(test)]
#[path = "forget_keys_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "forget_keys_store_tests.rs"]
mod store_tests;
