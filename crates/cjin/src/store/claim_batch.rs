//! The one exclusive claim: a batch run (spec section 10).

use super::predicates::{eq, keys, now_ms, values};
use ccsrv_db::{int_of, Db};

/// Claims batch kind `kind` (`record`, `tool-changed`) for this process, checked and taken in one immediate
/// transaction. Err names the live process holding it; a claim whose process is gone is taken over.
pub fn claim_batch(db: &Db, kind: &str) -> Result<(), String> {
    let me = std::process::id() as i64;
    db.write(|store| {
        let held = store.query("claims", Some(&eq("claims", "kind", kind)), &[], None, None).map_err(Db::kit)?;
        if let Some(row) = held.first() {
            let pid = int_of(row, "pid");
            if pid != me && alive(pid) {
                return Err(ccsrv_db::DbError::Backend(format!("another {kind} run (process {pid}) holds this repository; wait for it to finish")));
            }
        }
        let row = values(&[("kind", kind)], &[("pid", me), ("time", now_ms())]);
        store.upsert("claims", row, &keys(&["kind"])).map(|_| ()).map_err(Db::kit)
    })
    .map_err(|e| e.to_string().replace("database error: ", ""))
}

/// Gives the claim up when this process holds it.
pub fn release_batch(db: &Db, kind: &str) -> Result<(), String> {
    let me = std::process::id() as i64;
    db.write(|store| {
        let held = store.query("claims", Some(&eq("claims", "kind", kind)), &[], None, None).map_err(Db::kit)?;
        if held.first().is_some_and(|r| int_of(r, "pid") == me) {
            store.delete("claims", &eq("claims", "kind", kind)).map_err(Db::kit)?;
        }
        Ok(())
    })
    .map_err(|e| e.to_string())
}

fn alive(pid: i64) -> bool {
    std::process::Command::new("kill").args(["-0", &pid.to_string()]).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}
