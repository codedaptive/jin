use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS, MISSING};
use crate::observation_reads::feedback_id::feedback_id;
use crate::support::predicates::*;
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::{Faults, Held, REPEATED_FAULT};
use std::collections::BTreeSet;

impl Database {
    pub(crate) fn update_fault_records(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String> {
        self.write_holding("update_faults", Self::marked, |store, unread| {
            let asked: BTreeSet<&str> = completed.iter().copied().chain(faults.keys().map(String::as_str)).collect();
            let (previous, damaged) = held_faults(store, &asked, unread)?;
            for test in asked.into_iter().filter(|test| !damaged.contains(*test)) {
                if !faults.contains_key(test) {
                    store.delete("last_faults", &eq("last_faults", "test", test)).map_err(Db::kit)?;
                }
                if !faults.contains_key(test) || previous.get(test) != faults.get(test) {
                    let id = feedback_id(REPEATED_FAULT, test);
                    store.delete("findings", &eq("findings", "id", &id)).map_err(Db::kit)?;
                }
            }
            for (test, message) in faults.iter().filter(|(test, _)| !damaged.contains(test.as_str())) {
                let row = values(&[("test", test), ("message", message)], &[]);
                store.upsert("last_faults", row, &keys(&["test"])).map_err(Db::kit)?;
            }
            Ok((previous, Some(Held::default())))
        }).map_err(|e| self.failure("update_faults", e))
    }
}

fn held_faults(
    store: &dyn RowStore, asked: &BTreeSet<&str>, unread: &mut Vec<Unmet>,
) -> Result<(Faults, BTreeSet<String>), DbError> {
    let (mut readable, mut damaged) = (Faults::new(), BTreeSet::new());
    for row in store.query("last_faults", None, &[], None, None).map_err(Db::kit)? {
        let identity = vec![row.get("test").cloned()];
        let test = match row.text_in("test", "test") {
            Ok(test) => test,
            Err(reason) => {
                unread.push(unread_stored("last_faults", identity, "the store's last faults", LEFT_AS_IT_IS, &reason));
                continue;
            }
        };
        if !asked.contains(test) {
            continue;
        }
        match row.text_in("message", "message") {
            Ok(message) => {
                readable.insert(test.into(), message.into());
            }
            Err(reason) => {
                unread.push(unread_stored("last_faults", identity, test, MISSING, &reason));
                damaged.insert(test.to_owned());
            }
        }
    }
    Ok((readable, damaged))
}
