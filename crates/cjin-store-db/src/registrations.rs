//! Registrations in the repository database.
use super::predicates::*;
use super::Database;
use ccsrv_db::int_of;
use ccsrv_db::text_of;
use ccsrv_db::Db;
use cjin_rows::Row;
use cjin_store::*;
use std::collections::HashMap;
impl RegistrationIndex for Database {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        let mut out = Registrations::default();
        for name in tests {
            let selected = self.registrations_where(name)?;
            out.by_test.extend(selected.by_test);
            out.latest_key.extend(selected.latest_key);
            out.duration_ms.extend(selected.duration_ms);
        }
        Ok(out)
    }
    /// The rows of one registration.
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        self.0
            .read(|store| {
                if let Some((_, _, digest)) = self.links_of(store, "test", test, Some(key))?.first() {
                    return self.set_rows(store, digest);
                }
                let which = all_eq("registration_rows", &[("test", test), ("key", key)]);
                let rows = store.query("registration_rows", Some(&which), &[], None, None).map_err(Db::kit)?;
                Ok(rows.iter().map(|r| Row::new(&text_of(r, "kind"), text_of(r, "name"), text_of(r, "hash"))).collect())
            })
            .map_err(|e| e.to_string())
    }
}

impl Database {
    /// The registrations of `test` only: its old per-row registrations, its linked sets and its keys and durations. A
    /// save numbers its registration past every earlier one of the test, so two newest registrations sharing a time
    /// were saved before that, in one millisecond: which is newer cannot be told, so the test has none here and its
    /// stored results answer nothing until it runs again.
    fn registrations_where(&self, test: &str) -> Result<Registrations, String> {
        self.0
            .read(|store| {
                let mut out = Registrations::default();
                let which = |table| eq(table, "test", test);
                for row in store.query("registration_rows", Some(&which("registration_rows")), &[], None, None).map_err(Db::kit)? {
                    let r = Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash"));
                    out.by_test.entry(text_of(&row, "test")).or_default().entry(text_of(&row, "key")).or_default().push(r);
                }
                for (owner, key, digest) in self.links_of(store, "test", test, None)? {
                    let inputs = self.set_rows(store, &digest)?;
                    out.by_test.entry(owner).or_default().insert(key, inputs);
                }
                let mut latest: HashMap<String, (i64, usize)> = HashMap::new();
                for row in store.query("registrations", Some(&which("registrations")), &[], None, None).map_err(Db::kit)? {
                    let (test, time) = (text_of(&row, "test"), int_of(&row, "time"));
                    out.by_test.entry(test.clone()).or_default().entry(text_of(&row, "key")).or_default();
                    match latest.get(&test) {
                        Some((t, ties)) if time == *t => {
                            latest.insert(test.clone(), (time, ties + 1));
                        }
                        Some((t, _)) if time < *t => {}
                        _ => {
                            latest.insert(test.clone(), (time, 1));
                            out.latest_key.insert(test.clone(), text_of(&row, "key"));
                            out.duration_ms.insert(test, int_of(&row, "duration_ms"));
                        }
                    }
                }
                for (test, _) in latest.into_iter().filter(|(_, (_, ties))| *ties > 1) {
                    out.by_test.remove(&test);
                    out.latest_key.remove(&test);
                    out.duration_ms.remove(&test);
                }
                Ok(out)
            })
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
#[path = "registrations_tests.rs"]
mod tests;
