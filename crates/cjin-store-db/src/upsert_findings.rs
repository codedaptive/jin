use super::feedback_id::feedback_id;
use super::predicates::{keys, new_id_since, values};
use super::upsert_stamped::upsert_stamped;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::{now_ms, Finding};

pub(super) fn upsert_findings(store: &dyn RowStore, findings: &[Finding]) -> Result<(), DbError> {
    let key = keys(&["id"]);
    for finding in findings {
        let (id, kind, test, files, message) = match finding {
            Finding::Feedback { kind, tests, message } => {
                let joined = tests.join("\n");
                (feedback_id(kind, &joined), *kind, "", joined, message)
            }
            Finding::Event { kind, test, files, message } => (new_id_since(None), *kind, *test, files.join("\n"), message),
        };
        let row = values(
            &[("id", &id), ("kind", kind), ("test", test), ("files", &files), ("message", message)],
            &[("time", now_ms())],
        );
        match finding {
            Finding::Feedback { .. } => { upsert_stamped(store, "findings", row, &key, "time")?; }
            Finding::Event { .. } => { store.upsert("findings", row, &key).map_err(Db::kit)?; }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "upsert_findings_tests.rs"]
mod tests;
