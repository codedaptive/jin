use super::predicates::{all_eq, eq, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::Forgetting;

pub(super) fn forget_keys(
    store: &dyn RowStore, test: &str, keys: &[String], forgetting: &Forgetting,
) -> Result<usize, DbError> {
    let mut count = 0;
    for key in keys {
        let which = all_eq("observations", &[("test", test), ("key", key)]);
        for row in store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)? {
            let id = text_of(&row, "id");
            if int_of(&row, "forgotten") == 0 && forgetting.forgets(&id, &text_of(&row, "outcome")) {
                count += store.update("observations", values(&[], &[("forgotten", 1)]), &eq("observations", "id", &id))
                    .map_err(Db::kit)?;
            }
        }
    }
    Ok(count)
}

#[cfg(test)]
#[path = "forget_keys_tests.rs"]
mod tests;
