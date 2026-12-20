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
    fn latest_keys(&self, tests: &[String]) -> Result<HashMap<String, Newest>, String> {
        self.latest_keys_among(tests)
    }
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        self.check("registrations_of", std::time::Instant::now())?;
        self.read("registrations_of", |store| {
                let mut out = Registrations::default();
                let mut sets = SetCache::new(self.1 >= super::INDEXED);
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
                    return Ok(SetCache::new(self.1 >= super::INDEXED).rows(store, digest)?.map(|rows| rows.to_vec()).unwrap_or_default());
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
        let mut latest: Option<(i64, Newest, Option<i64>)> = None;
        for row in store.query("registrations", Some(&which("registrations")), &[], None, None).map_err(Db::kit)? {
            let pair = (text_of(&row, "test"), text_of(&row, "key"));
            let missing = gone.contains(&pair);
            let (owner, key) = pair;
            let newest = if missing {
                Newest::Unusable
            } else {
                out.by_test.entry(owner).or_default().entry(key.clone()).or_default();
                Newest::Usable(key)
            };
            let time = int_of(&row, "time");
            match &mut latest {
                Some((t, best, duration)) if time == *t => {
                    *duration = None;
                    if missing {
                        *best = Newest::Unusable;
                    }
                }
                Some((t, ..)) if time < *t => {}
                _ => latest = Some((time, newest, Some(int_of(&row, "duration_ms")))),
            }
        }
        Self::record_latest(&mut out, test, latest);
        Ok(out)
    }

    fn record_latest(out: &mut Registrations, test: &str, latest: Option<(i64, Newest, Option<i64>)>) {
        match latest {
            Some((_, newest, Some(duration))) => {
                out.latest_key.insert(test.into(), newest);
                out.duration_ms.insert(test.into(), duration);
            }
            Some((_, Newest::Unusable, None)) => {
                out.latest_key.insert(test.into(), Newest::Unusable);
            }
            Some((_, Newest::Usable(_), None)) => {
                out.by_test.remove(test);
            }
            None => {}
        }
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
