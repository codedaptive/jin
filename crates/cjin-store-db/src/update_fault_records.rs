use super::feedback_id::feedback_id;
use super::predicates::*;
use super::Database;
use ccsrv_db::{text_of, Db};
use cjin_store::{Faults, REPEATED_FAULT};

impl Database {
    pub(super) fn update_fault_records(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String> {
        self.write("update_faults", |store| {
            let mut previous = Faults::new();
            let asked: std::collections::BTreeSet<&str> = completed.iter().copied().chain(faults.keys().map(String::as_str)).collect();
            for test in asked {
                for row in store.query("last_faults", Some(&eq("last_faults", "test", test)), &[], Some(1), None).map_err(Db::kit)? {
                    previous.insert(test.to_string(), text_of(&row, "message"));
                }
            }
            for test in completed {
                if previous.contains_key(*test) {
                    store.delete("last_faults", &eq("last_faults", "test", test)).map_err(Db::kit)?;
                }
            }
            for test in completed.iter().copied().chain(faults.keys().map(String::as_str)) {
                if !faults.contains_key(test) || previous.get(test) != faults.get(test) {
                    let id = feedback_id(REPEATED_FAULT, test);
                    store.delete("findings", &eq("findings", "id", &id)).map_err(Db::kit)?;
                }
            }
            for (test, message) in faults {
                let row = values(&[("test", test), ("message", message)], &[]);
                store.upsert("last_faults", row, &keys(&["test"])).map_err(Db::kit)?;
            }
            Ok(previous)
        }).map_err(|e| self.failure("update_faults", e))
    }
}
