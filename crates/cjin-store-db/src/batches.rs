//! Batches in the repository database.
use super::predicates::*;
use super::Database;
use ccsrv_db::int_of;
use ccsrv_db::Db;
use cjin_store::*;
impl Batches for Database {
    /// Claims batch kind `kind` (`record`, `tool-changed`) for this process, checked and taken in one immediate
    /// transaction. Err names the live process holding it; a claim whose process is gone is taken over.
    fn claim_batch(&self, kind: &str, me: i64, alive: &dyn Fn(i64) -> bool) -> Result<(), String> {
        self.0
            .write(|store| {
                let held = store.query("claims", Some(&eq("claims", "kind", kind)), &[], None, None).map_err(Db::kit)?;
                if let Some(row) = held.first() {
                    let pid = int_of(row, "pid");
                    if pid != me && alive(pid) {
                        return Err(ccsrv_db::DbError::Backend(format!(
                            "another {kind} run (process {pid}) holds this repository; wait for it to finish"
                        )));
                    }
                }
                let row = values(&[("kind", kind)], &[("pid", me), ("time", now_ms())]);
                store.upsert("claims", row, &keys(&["kind"])).map(|_| ()).map_err(Db::kit)
            })
            .map_err(|e| e.to_string().replace("database error: ", ""))
    }

    /// Gives the claim up when this process holds it.
    fn release_batch(&self, kind: &str, me: i64) -> Result<(), String> {
        self.0
            .write(|store| {
                let held = store.query("claims", Some(&eq("claims", "kind", kind)), &[], None, None).map_err(Db::kit)?;
                if held.first().is_some_and(|r| int_of(r, "pid") == me) {
                    store.delete("claims", &eq("claims", "kind", kind)).map_err(Db::kit)?;
                }
                Ok(())
            })
            .map_err(|e| e.to_string())
    }

    /// True when the recording run completed for `platform`.
    fn is_recorded(&self, platform: &str) -> Result<bool, String> {
        self.0
            .read(|store| {
                let rows =
                    store.query("recordings", Some(&eq("recordings", "platform", platform)), &[], None, None).map_err(Db::kit)?;
                Ok(rows.first().is_some_and(|r| int_of(r, "completed") != 0))
            })
            .map_err(|e| e.to_string())
    }

    /// Records that the recording run for `platform` completed with `tests` tests.
    fn set_recorded(&self, platform: &str, tests: i64) -> Result<(), String> {
        self.0
            .write(|store| {
                let row = values(&[("platform", platform)], &[("tests", tests), ("completed", 1)]);
                store.upsert("recordings", row, &keys(&["platform"])).map(|_| ()).map_err(Db::kit)
            })
            .map_err(|e| e.to_string())
    }
}
