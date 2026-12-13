//! Whether this repository is recorded on this platform.

use super::predicates::{eq, keys, values};
use ccsrv_db::{int_of, Db};

/// True when the recording run completed for `platform`.
pub fn is_recorded(db: &Db, platform: &str) -> Result<bool, String> {
    db.read(|store| {
        let rows = store.query("recordings", Some(&eq("recordings", "platform", platform)), &[], None, None).map_err(Db::kit)?;
        Ok(rows.first().is_some_and(|r| int_of(r, "completed") != 0))
    })
    .map_err(|e| e.to_string())
}

/// Records that the recording run for `platform` completed with `tests` tests.
pub fn set_recorded(db: &Db, platform: &str, tests: i64) -> Result<(), String> {
    db.write(|store| {
        let row = values(&[("platform", platform)], &[("tests", tests), ("completed", 1)]);
        store.upsert("recordings", row, &keys(&["platform"])).map(|_| ()).map_err(Db::kit)
    })
    .map_err(|e| e.to_string())
}
