//! `forget`: clearing an error or dispute the machine caused.

use super::predicates::{all_eq, values};
use ccsrv_db::Db;

/// Marks every observation of `test` under each of `keys` (its registrations that match the tree) forgotten,
/// in one transaction; returns how many.
pub fn forget_test(db: &Db, test: &str, keys: &[String]) -> Result<usize, String> {
    db.write(|store| {
        let mut count = 0;
        for key in keys {
            let which = all_eq("observations", &[("test", test), ("key", key)]);
            count += store.update("observations", values(&[], &[("forgotten", 1)]), &which).map_err(Db::kit)?;
        }
        Ok(count)
    })
    .map_err(|e| e.to_string())
}
