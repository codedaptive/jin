//! History in the repository database.
use super::predicates::*;
use super::Database;
use ccsrv_db::persistence_kit::{Column, OrderClause};
use ccsrv_db::{int_of, text_of, Db};
use cjin_store::*;
use sha2::{Digest, Sha256};

/// Feedback is unique per kind and ordered list of tests.
fn feedback_id(kind: &str, joined: &str) -> String {
    let digest = Sha256::digest(format!("{kind}\n{joined}").as_bytes());
    digest.iter().take(12).map(|b| format!("{b:02x}")).collect()
}

impl History for Database {
    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String> {
        let mut out = PendingTests::new();
        for test in tests {
            let which = eq("findings", "id", &feedback_id("pending", test));
            let rows = self.0.read(|store| {
                store.query("findings", Some(&which), &[], None, None).map_err(Db::kit)
            }).map_err(|e| e.to_string())?;
            for row in rows {
                let inputs = super::decode_rows(&text_of(&row, "files"))?;
                out.insert(text_of(&row, "test"), (text_of(&row, "message"), inputs));
            }
        }
        Ok(out)
    }

    fn save_pending(&self, test: &str, reason: &str, inputs: &[cjin_rows::Row]) -> Result<(), String> {
        let files = super::encode_rows(inputs)?;
        self.0.write(|store| {
            let id = feedback_id("pending", test);
            let row = values(&[("id", &id), ("kind", "pending"), ("test", test), ("files", &files),
                ("message", reason)], &[("time", now_ms())]);
            store.upsert("findings", row, &keys(&["id"])).map(|_| ()).map_err(Db::kit)
        }).map_err(|e| e.to_string())
    }

    fn clear_pending(&self, tests: &[&str]) -> Result<(), String> {
        self.0.write(|store| {
            for test in tests {
                let id = feedback_id("pending", test);
                store.delete("findings", &eq("findings", "id", &id)).map_err(Db::kit)?;
            }
            Ok(())
        }).map_err(|e| e.to_string())
    }

    fn update_faults(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String> {
        self.0.write(|store| {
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
        }).map_err(|e| e.to_string())
    }

    fn save_findings(&self, findings: &[Finding]) -> Result<(), String> {
        if findings.is_empty() { return Ok(()); }
        let rows: Vec<_> = findings.iter().map(|finding| {
            let (id, kind, test, files, message) = match finding {
                Finding::Feedback { kind, tests, message } => {
                    let joined = tests.join("\n");
                    (feedback_id(kind, &joined), *kind, "", joined, message)
                }
                Finding::Event { kind, test, files, message } => (new_id(), *kind, *test, files.join("\n"), message),
            };
            values(&[("id", &id), ("kind", kind), ("test", test), ("files", &files), ("message", message)],
                &[("time", now_ms())])
        }).collect();
        let key = keys(&["id"]);
        self.0.write(|store| {
            for row in rows {
                store.upsert("findings", row, &key).map_err(Db::kit)?;
            }
            Ok(())
        }).map_err(|e| e.to_string())
    }

    /// Appends the invocation's row.
    fn save_invocation(&self, call: &Invocation) -> Result<(), String> {
        self.0
            .write(|store| {
                let id = new_id();
                let row = values(
                    &[("id", &id), ("caller", call.caller), ("kind", call.kind), ("reason", call.reason)],
                    &[
                        ("picked", call.picked),
                        ("answered", call.answered),
                        ("ran", call.ran),
                        ("refused", call.refused),
                        ("seconds", call.seconds),
                    ],
                );
                store.insert("invocations", row).map(|_| ()).map_err(Db::kit)
            })
            .map_err(|e| e.to_string())
    }

    /// Returns the findings in time order with their kinds.
    fn findings(&self) -> Result<Vec<(String, String)>, String> {
        self.0
            .read(|store| {
                let mut rows = store.query("findings", None, &[], None, None).map_err(Db::kit)?;
                rows.sort_by_key(|r| int_of(r, "time"));
                Ok(rows.iter().map(|r| (text_of(r, "kind"), text_of(r, "message"))).collect::<Vec<_>>())
            })
            .map_err(|e| e.to_string())
    }
}

impl Database {
    /// Reports whether the preceding ordinary proof left work, for the closing batch announcement. Reads the newest
    /// invocation alone, through the index on its id (ids grow with time).
    pub fn continuing_proof(&self) -> Result<bool, String> {
        let order = [OrderClause::descending(Column::new("invocations", "id"))];
        self.0
            .read(|store| {
                let calls = store.query("invocations", None, &order, Some(1), None).map_err(Db::kit)?;
                let latest = calls.first();
                Ok(latest.is_some_and(|r| {
                    text_of(r, "kind") == "prove"
                        && int_of(r, "refused") == 0
                        && int_of(r, "picked") > int_of(r, "answered") + int_of(r, "ran")
                }))
            })
            .map_err(|e| e.to_string())
    }
}
