//! Every registration's key and duration, without its rows.

use super::predicates::all_eq;
use crate::rows::Row;
use ccsrv_db::{int_of, text_of, Db};
use std::collections::HashMap;

/// Each test's registrations as (key, duration in ms, time), newest last.
pub fn registrations_index(db: &Db) -> Result<HashMap<String, Vec<(String, i64, i64)>>, String> {
    db.read(|store| {
        let mut out: HashMap<String, Vec<(String, i64, i64)>> = HashMap::new();
        for row in store.query("registrations", None, &[], None, None).map_err(Db::kit)? {
            out.entry(text_of(&row, "test")).or_default().push((text_of(&row, "key"), int_of(&row, "duration_ms"), int_of(&row, "time")));
        }
        for regs in out.values_mut() {
            regs.sort_by_key(|r| r.2);
        }
        Ok(out)
    })
    .map_err(|e| e.to_string())
}

/// The rows of one registration.
pub fn rows_of(db: &Db, test: &str, key: &str) -> Result<Vec<Row>, String> {
    db.read(|store| {
        let which = all_eq("registration_rows", &[("test", test), ("key", key)]);
        let rows = store.query("registration_rows", Some(&which), &[], None, None).map_err(Db::kit)?;
        Ok(rows.iter().map(|r| Row::new(&text_of(r, "kind"), text_of(r, "name"), text_of(r, "hash"))).collect())
    })
    .map_err(|e| e.to_string())
}
