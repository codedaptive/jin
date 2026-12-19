use super::predicates::*;
use super::Database;
use ccsrv_db::int_of;
use ccsrv_db::text_of;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use super::set_cache::SetCache;
use cjin_rows::Row;
use cjin_store::*;
use std::collections::{HashMap, HashSet};
impl RegistrationIndex for Database {
    fn latest_keys(&self, tests: &[String]) -> Result<HashMap<String, String>, String> {
        self.latest_keys_among(tests)
    }
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        self.check("registrations_of", std::time::Instant::now())?;
        self.read("registrations_of", |store| {
                let mut out = Registrations::default();
                let mut sets = SetCache::default();
                for name in tests {
                    let selected = self.registrations_where(store, name, &mut sets)?;
                    out.by_test.extend(selected.by_test);
                    out.latest_key.extend(selected.latest_key);
                    out.duration_ms.extend(selected.duration_ms);
                }
                Ok(out)
            })
            .map_err(|e| self.failure("registrations_of", e))
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        self.read("rows_of", |store| {
                if let Some((_, _, digest)) = self.links_of(store, "test", test, Some(key))?.first() {
                    return Ok(SetCache::default().rows(store, digest)?.map(|rows| rows.to_vec()).unwrap_or_default());
                }
                let which = all_eq("registration_rows", &[("test", test), ("key", key)]);
                let rows = store.query("registration_rows", Some(&which), &[], None, None).map_err(Db::kit)?;
                Ok(rows.iter().map(|r| Row::new(&text_of(r, "kind"), text_of(r, "name"), text_of(r, "hash"))).collect())
            })
            .map_err(|e| self.failure("rows_of", e))
    }
}

impl Database {
    fn registrations_where(
        &self, store: &dyn RowStore, test: &str, sets: &mut SetCache,
    ) -> Result<Registrations, DbError> {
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
        let gone = self.apply_links(store, test, sets, &mut out)?;
        let mut latest: HashMap<String, (i64, usize)> = HashMap::new();
        for row in store.query("registrations", Some(&which("registrations")), &[], None, None).map_err(Db::kit)? {
            let pair = (text_of(&row, "test"), text_of(&row, "key"));
            if gone.contains(&pair) {
                continue;
            }
            let (test, key) = pair;
            let time = int_of(&row, "time");
            out.by_test.entry(test.clone()).or_default().entry(key.clone()).or_default();
            match latest.get(&test) {
                Some((t, ties)) if time == *t => {
                    latest.insert(test.clone(), (time, ties + 1));
                }
                Some((t, _)) if time < *t => {}
                _ => {
                    latest.insert(test.clone(), (time, 1));
                    out.latest_key.insert(test.clone(), key);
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
    }

    fn apply_links(
        &self, store: &dyn RowStore, test: &str, sets: &mut SetCache,
        out: &mut Registrations,
    ) -> Result<HashSet<(String, String)>, DbError> {
        let mut gone = HashSet::new();
        for (owner, key, digest) in self.links_of(store, "test", test, None)? {
            if let Some(inputs) = sets.rows(store, &digest)? {
                out.by_test.entry(owner).or_default().insert(key, inputs);
                continue;
            }
            if let Some(keys) = out.by_test.get_mut(&owner) {
                keys.remove(&key);
                if keys.is_empty() {
                    out.by_test.remove(&owner);
                }
            }
            gone.insert((owner, key));
        }
        Ok(gone)
    }
}

#[cfg(test)]
#[path = "registrations_tests.rs"]
mod tests;
