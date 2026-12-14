//! Observations in the repository database.
use super::predicates::*;
use super::Database;
use ccsrv_db::int_of;
use ccsrv_db::text_of;
use ccsrv_db::Db;
use cjin_store::*;
use std::collections::HashMap;
impl Observations for Database {
    /// The observations of each (test, key) that are not forgotten, oldest first.
    fn all_observations(&self) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        self.0
            .read(|store| {
                let mut out: HashMap<(String, String), Vec<Observation>> = HashMap::new();
                let mut rows = store.query("observations", None, &[], None, None).map_err(Db::kit)?;
                rows.sort_by_key(|r| int_of(r, "time"));
                for row in rows {
                    if int_of(&row, "forgotten") != 0 {
                        continue;
                    }
                    let observation = Observation { id: text_of(&row, "id"), outcome: text_of(&row, "outcome") };
                    out.entry((text_of(&row, "test"), text_of(&row, "key"))).or_default().push(observation);
                }
                Ok(out)
            })
            .map_err(|e| e.to_string())
    }

    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.0.read(|store| {
            let which = eq("outputs", "id", id);
            let rows = store.query("outputs", Some(&which), &[], None, None).map_err(Db::kit)?;
            Ok(rows.first().map(|row| text_of(row, "text")))
        }).map_err(|e| e.to_string())
    }

    /// Writes the registration (kept when it exists), its rows, its reverse-index rows, the observation (always
    /// appended) and the output, in one immediate transaction. Returns the observation's id (the result id).
    fn save_run(&self, run: &SavedRun) -> Result<String, String> {
        let imports = serde_json::to_string(run.imports).map_err(|e| e.to_string())?;
        let id = new_id();
        let time = now_ms();
        self.0
            .write(|store| {
                let reg = values(
                    &[("test", run.test), ("key", run.key), ("platform", run.platform)],
                    &[("duration_ms", run.duration_ms), ("time", time)],
                );
                store.upsert("registrations", reg, &keys(&["test", "key"])).map_err(Db::kit)?;
                let identity = [("test", run.test), ("key", run.key)];
                if run.imports.is_empty() {
                    store.delete("imports", &all_eq("imports", &identity)).map_err(Db::kit)?;
                } else {
                    let data = values(&[identity[0], identity[1], ("edges", &imports)], &[]);
                    store.upsert("imports", data, &keys(&["test", "key"])).map_err(Db::kit)?;
                }
                for row in run.rows {
                    let fields = [
                        ("test", run.test),
                        ("key", run.key),
                        ("kind", row.kind.as_str()),
                        ("name", row.name.as_str()),
                        ("hash", row.hash.as_str()),
                    ];
                    store
                        .upsert("registration_rows", values(&fields, &[]), &keys(&["test", "key", "kind", "name"]))
                        .map_err(Db::kit)?;
                    store
                        .upsert("paths", values(&fields, &[]), &keys(&["kind", "name", "hash", "test", "key"]))
                        .map_err(Db::kit)?;
                    let distinct = [("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
                    store.upsert("row_hashes", values(&distinct, &[]), &keys(&["kind", "name", "hash"])).map_err(Db::kit)?;
                }
                if let Some((name, hash, members)) = run.group {
                    super::paths::save_group(store, name, hash, members)?;
                }
                let observation = values(
                    &[("id", &id), ("test", run.test), ("key", run.key), ("outcome", run.outcome), ("caller", run.caller)],
                    &[("forgotten", 0), ("time", time)],
                );
                store.insert("observations", observation).map_err(Db::kit)?;
                // Captured streams can follow the traceback. Keep the entire failure.
                let kept = if run.outcome == "pass" {
                    run.output.char_indices().rev().nth(64 * 1024 - 1).map_or(run.output, |(i, _)| &run.output[i..])
                } else {
                    run.output
                };
                store.insert("outputs", values(&[("id", &id), ("text", kept)], &[])).map_err(Db::kit)?;
                Ok(())
            })
            .map_err(|e| e.to_string())?;
        Ok(id)
    }

    /// Marks every observation of `test` under each of `keys` (its registrations that match the tree) forgotten,
    /// in one transaction; returns how many.
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        self.0
            .write(|store| {
                let mut count = 0;
                for key in keys {
                    let which = all_eq("observations", &[("test", test), ("key", key)]);
                    count += store.update("observations", values(&[], &[("forgotten", 1)]), &which).map_err(Db::kit)?;
                }
                Ok(count)
            })
            .map_err(|e| e.to_string())
    }
}
