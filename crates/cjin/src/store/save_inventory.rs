//! Recording a discovery.

use super::predicates::{keys, now_ms, values};
use crate::rows::Row;
use ccsrv_db::Db;

/// Records the tests a complete, successful discovery of `source` listed, under its registration `key` and
/// `rows`, in one transaction.
pub fn save_inventory(db: &Db, source: &str, key: &str, rows: &[Row], tests: &[String]) -> Result<(), String> {
    db.write(|store| {
        let listed = tests.join("\n");
        let inventory = values(&[("source", source), ("key", key), ("tests", &listed)], &[("time", now_ms())]);
        store.upsert("inventory", inventory, &keys(&["source", "key"])).map_err(Db::kit)?;
        for row in rows {
            let fields = [("source", source), ("key", key), ("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
            store.upsert("inventory_rows", values(&fields, &[]), &keys(&["source", "key", "kind", "name"])).map_err(Db::kit)?;
        }
        Ok(())
    })
    .map_err(|e| e.to_string())
}
