use super::predicates::*;
use super::Database;
use ccsrv_db::int_of;
use ccsrv_db::text_of;
use ccsrv_db::Db;
use cjin_rows::Row;
use cjin_store::*;
use std::collections::HashMap;
impl RegistrationIndex for Database {
    fn latest_keys(&self, tests: &[String]) -> Result<HashMap<String, String>, String> {
        self.latest_keys_among(tests)
    }
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        self.check("registrations_of", std::time::Instant::now())?;
        let mut out = Registrations::default();
        let mut sets = HashMap::new();
        for name in tests {
            let selected = self.registrations_where(name, &mut sets)?;
            out.by_test.extend(selected.by_test);
            out.latest_key.extend(selected.latest_key);
            out.duration_ms.extend(selected.duration_ms);
        }
        Ok(out)
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        self.read("rows_of", |store| {
                if let Some((_, _, digest)) = self.links_of(store, "test", test, Some(key))?.first() {
                    return self.set_rows(store, digest);
                }
                let which = all_eq("registration_rows", &[("test", test), ("key", key)]);
                let rows = store.query("registration_rows", Some(&which), &[], None, None).map_err(Db::kit)?;
                Ok(rows.iter().map(|r| Row::new(&text_of(r, "kind"), text_of(r, "name"), text_of(r, "hash"))).collect())
            })
            .map_err(|e| self.failure("rows_of", e))
    }
}

impl Database {
    fn registrations_where(&self, test: &str, sets: &mut HashMap<String, SharedRows>) -> Result<Registrations, String> {
        self.read("registrations_of", |store| {
                let mut out = Registrations::default();
                let which = |table| eq(table, "test", test);
                let mut direct: HashMap<(String, String), Vec<Row>> = HashMap::new();
                for row in store.query("registration_rows", Some(&which("registration_rows")), &[], None, None).map_err(Db::kit)? {
                    let r = Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash"));
                    direct.entry((text_of(&row, "test"), text_of(&row, "key"))).or_default().push(r);
                }
                for ((owner, key), rows) in direct {
                    out.by_test.entry(owner).or_default().insert(key, rows.into());
                }
                for (owner, key, digest) in self.links_of(store, "test", test, None)? {
                    let inputs = match sets.get(&digest) {
                        Some(shared) => shared.clone(),
                        None => {
                            let shared = SharedRows::from(self.set_rows(store, &digest)?);
                            sets.insert(digest, shared.clone());
                            shared
                        }
                    };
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
            .map_err(|e| self.failure("registrations_of", e))
    }
}

#[cfg(test)]
#[path = "registrations_tests.rs"]
mod tests;
