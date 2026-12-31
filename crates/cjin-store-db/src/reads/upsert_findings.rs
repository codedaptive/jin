use super::next_time::next_time;
use super::protected_findings::protected_findings;
use crate::calls::unmet::Unmet;
use crate::observation_reads::feedback_id::feedback_id;
use crate::support::predicates::{keys, new_id_since, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::Finding;
use std::collections::BTreeSet;

pub(crate) fn upsert_findings(store: &dyn RowStore, findings: &[Finding], unread: &mut Vec<Unmet>) -> Result<(), DbError> {
    if findings.is_empty() { return Ok(()); }
    let mut feedback_ids = BTreeSet::new();
    let mut batch = Vec::with_capacity(findings.len());
    for finding in findings {
        batch.push(match finding {
            Finding::Feedback { kind, tests, message } => {
                let joined = tests.join("\n");
                let id = feedback_id(kind, &joined);
                feedback_ids.insert(id.clone());
                (id, *kind, "", joined, message)
            }
            Finding::Event { kind, test, files, message } => (new_id_since(None), *kind, *test, files.join("\n"), message),
        });
    }
    let (protected, mut last) = protected_findings(store, &feedback_ids, unread)?;
    let key = keys(&["id"]);
    for (id, kind, test, files, message) in batch {
        if protected.contains(&id) { continue; }
        let time = next_time(last);
        let row = values(
            &[("id", &id), ("kind", kind), ("test", test), ("files", &files), ("message", message)],
            &[("time", time)],
        );
        store.upsert("findings", row, &key).map_err(Db::kit)?;
        last = Some(time);
    }
    Ok(())
}

#[cfg(test)]
#[path = "upsert_findings_tests.rs"]
mod tests;
