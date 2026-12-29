use super::{predicates::*, set_cache::SetCache};
use crate::{observed::{key_times, record_missing, unreadable_time}, Database};
use ccsrv_db::{int_of, persistence_kit::RowStore, text_of, Db, DbError};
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
                let mut sets = SetCache::default();
                for name in tests {
                    let selected = self.registrations_where(store, name, &mut sets)?;
                    out.by_test.extend(selected.by_test);
                    out.latest_key.extend(selected.latest_key);
                    out.duration_ms.extend(selected.duration_ms);
                    out.missing.extend(selected.missing);
                    out.unreadable_inputs.extend(selected.unreadable_inputs);
                    out.unread.extend(selected.unread);
                }
                Ok(out)
            })
            .map_err(|e| self.failure("registrations_of", e))
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        self.read("rows_of", |store| {
                if let Some((_, _, digest)) = self.links_of(store, "test", test, Some(key))?.first() {
                    let Some(digest) = digest else { return Ok(Vec::new()) };
                    let rows = SetCache::default().rows(self, store, digest)?.map(|rows| rows.to_vec()).unwrap_or_default();
                    self.name_old_startups(test, &rows);
                    return Ok(rows);
                }
                let which = all_eq("registration_rows", &[("test", test), ("key", key)]);
                let rows = store.query("registration_rows", Some(&which), &[], None, None).map_err(Db::kit)?;
                let rows: Vec<_> = rows.iter().map(|r| Row::new(&text_of(r, "kind"), text_of(r, "name"), text_of(r, "hash"))).collect();
                self.name_old_startups(test, &rows);
                Ok(rows)
            })
            .map_err(|e| self.failure("rows_of", e))
    }
}
impl Database {
    pub(crate) fn registrations_where(
        &self, store: &dyn RowStore, test: &str, sets: &mut SetCache,
    ) -> Result<Registrations, DbError> {
        let mut out = Registrations::default();
        let which = |table| eq(table, "test", test);
        let rows = crate::observed::observation_rows(store, &[test])?.remove(test).unwrap_or_default();
        let registrations = store.query("registrations", Some(&which("registrations")), &[], None, None).map_err(Db::kit)?;
        let times = key_times(&rows);
        let (groups, unread) = crate::observed::keyless(&rows, &times);
        if !unread.is_empty() {
            out.unread.insert(test.into(), unread);
        }
        let mut direct: HashMap<(String, String), Vec<Row>> = HashMap::new();
        for row in store.query("registration_rows", Some(&which("registration_rows")), &[], None, None).map_err(Db::kit)? {
            let r = Row::new(&text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash"));
            direct.entry((text_of(&row, "test"), text_of(&row, "key"))).or_default().push(r);
        }
        for ((owner, key), rows) in direct {
            out.by_test.entry(owner).or_default().insert(key, rows.into());
        }
        let gone = self.apply_links(store, test, sets, &mut out)?;
        out.by_test.iter().for_each(|(owner, keys)| keys.values().for_each(|rows| self.name_old_startups(owner, rows)));
        let mut latest: Option<(RecordTime, Newest, Option<i64>)> = None;
        let lost = crate::observed::keyless_missing(&groups);
        let mut records: Vec<_> = lost.iter().map(|key| (key.to_string(), None, Some(UNREADABLE_KEY.into()))).collect();
        let mut cleared = HashSet::new();
        for row in registrations {
            let pair = (text_of(&row, "test"), text_of(&row, "key"));
            let time = times.get(&pair.1).copied().flatten();
            let reason = if unreadable_time(time, &row) {
                Some(UNREADABLE_TIME)
            } else {
                gone.contains(&pair).then_some(UNREADABLE_INPUTS)
            };
            let (owner, key) = pair;
            if time.is_none() && reason.is_none() {
                cleared.insert(key);
                continue;
            }
            records.push((key.clone(), time, reason.map(String::from)));
            let Some(time) = time else { continue };
            let missing = reason.is_some() || lost.contains(key.as_str());
            let newest = if missing {
                Newest::Unusable(key)
            } else {
                out.by_test.entry(owner).or_default().entry(key.clone()).or_default();
                Newest::Usable(key)
            };
            match &mut latest {
                Some((t, best, duration)) if time == *t => {
                    *duration = None;
                    if missing && (best.usable().is_some() || newest.key() < best.key()) {
                        *best = newest;
                    }
                }
                Some((t, ..)) if time < *t => {}
                _ => latest = Some((time, newest, Some(int_of(&row, "duration_ms")))),
            }
        }
        Self::record_latest(&mut out, test, latest);
        record_missing(&mut out, test, gone, records, &cleared);
        Ok(out)
    }

    fn record_latest(out: &mut Registrations, test: &str, latest: Option<(RecordTime, Newest, Option<i64>)>) {
        match latest {
            Some((_, newest, Some(duration))) => {
                out.latest_key.insert(test.into(), newest);
                out.duration_ms.insert(test.into(), duration);
            }
            Some((_, newest @ Newest::Unusable(_), None)) => {
                out.latest_key.insert(test.into(), newest);
            }
            Some((_, Newest::Usable(_), None)) => {
                out.by_test.remove(test);
            }
            None => {}
        }
    }

    fn apply_links(
        &self, store: &dyn RowStore, test: &str, sets: &mut SetCache, out: &mut Registrations,
    ) -> Result<HashSet<(String, String)>, DbError> {
        let mut gone = HashSet::new();
        for (owner, key, digest) in self.links_of(store, "test", test, None)? {
            if let Some(inputs) = digest.map_or(Ok(None), |id| sets.rows(self, store, &id))? {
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
