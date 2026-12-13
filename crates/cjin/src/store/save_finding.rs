//! Recording a finding for the owner of a file.

use super::predicates::{new_id, now_ms, values};
use ccsrv_db::Db;

/// Appends a finding: its kind (`slow`, `over-broad`, `error`, `disputed`, `gap`), the test, the files and the message.
pub fn save_finding(db: &Db, kind: &str, test: &str, files: &[String], message: &str) -> Result<(), String> {
    db.write(|store| {
        let (id, files) = (new_id(), files.join("\n"));
        let row = values(&[("id", &id), ("kind", kind), ("test", test), ("files", &files), ("message", message)], &[("time", now_ms())]);
        store.insert("findings", row).map(|_| ()).map_err(Db::kit)
    })
    .map_err(|e| e.to_string())
}
