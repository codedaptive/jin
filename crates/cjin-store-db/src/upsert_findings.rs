use super::feedback_id::feedback_id;
use super::later_time::later_time;
use super::predicates::{keys, new_id_since, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::{now_ms, Finding};

pub(super) fn upsert_findings(store: &dyn RowStore, findings: &[Finding]) -> Result<(), DbError> {
    let key = keys(&["id"]);
    for finding in findings {
        let (id, kind, test, files, message, time) = match finding {
            Finding::Feedback { kind, tests, message } => {
                let joined = tests.join("\n");
                let id = feedback_id(kind, &joined);
                let time = later_time(store, "findings", None)?;
                (id, *kind, "", joined, message, time)
            }
            Finding::Event { kind, test, files, message } => {
                (new_id_since(None), *kind, *test, files.join("\n"), message, now_ms())
            }
        };
        let row = values(
            &[("id", &id), ("kind", kind), ("test", test), ("files", &files), ("message", message)],
            &[("time", time)],
        );
        store.upsert("findings", row, &key).map_err(Db::kit)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "upsert_findings_tests.rs"]
mod tests;
