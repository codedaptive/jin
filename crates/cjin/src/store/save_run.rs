//! Recording one test run.

use super::predicates::{keys, new_id, now_ms, values};
use crate::rows::Row;
use ccsrv_db::Db;

/// One test run to record: its registration (key and rows), how long it took, its outcome and output.
pub struct SavedRun<'a> {
    pub test: &'a str,
    pub key: &'a str,
    pub rows: &'a [Row],
    pub duration_ms: i64,
    pub platform: &'a str,
    pub outcome: &'a str,
    pub output: &'a str,
    pub caller: &'a str,
    /// A group row's members to store once: (name, hash, members).
    pub group: Option<(&'a str, &'a str, &'a [Row])>,
}

/// Writes the registration (kept when it exists), its rows, its reverse-index rows, the observation (always
/// appended) and the output, in one immediate transaction. Returns the observation's id (the result id).
pub fn save_run(db: &Db, run: &SavedRun) -> Result<String, String> {
    let id = new_id();
    let time = now_ms();
    db.write(|store| {
        let reg = values(&[("test", run.test), ("key", run.key), ("platform", run.platform)], &[("duration_ms", run.duration_ms), ("time", time)]);
        store.upsert("registrations", reg, &keys(&["test", "key"])).map_err(Db::kit)?;
        for row in run.rows {
            let fields = [("test", run.test), ("key", run.key), ("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
            store.upsert("registration_rows", values(&fields, &[]), &keys(&["test", "key", "kind", "name"])).map_err(Db::kit)?;
            store.upsert("paths", values(&fields, &[]), &keys(&["kind", "name", "hash", "test", "key"])).map_err(Db::kit)?;
            let distinct = [("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
            store.upsert("row_hashes", values(&distinct, &[]), &keys(&["kind", "name", "hash"])).map_err(Db::kit)?;
        }
        if let Some((name, hash, members)) = run.group {
            super::save_group(store, name, hash, members)?;
        }
        let observation = values(
            &[("id", &id), ("test", run.test), ("key", run.key), ("outcome", run.outcome), ("caller", run.caller)],
            &[("forgotten", 0), ("time", time)],
        );
        store.insert("observations", observation).map_err(Db::kit)?;
        let kept: String = run.output.chars().rev().take(64 * 1024).collect::<Vec<_>>().into_iter().rev().collect();
        store.insert("outputs", values(&[("id", &id), ("text", &kept)], &[])).map_err(Db::kit)?;
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    Ok(id)
}
