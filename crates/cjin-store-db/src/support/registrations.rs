use super::{predicates::*, set_cache::SetCache};
use crate::{calls::{readable_call::TypedRow, unmet::{unread_stored, Unmet, MISSING}}, observed::{key_times, newest_time, record_missing, unreadable_time}, Database};
use ccsrv_db::{persistence_kit::{RowStore, StorageRow, TypedValue::Text}, text_of, Db, DbError};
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
    fn file_times_of(&self, files: &[(String, String)]) -> Result<HashMap<(String, String), i64>, String> {
        self.check("file_times_of", std::time::Instant::now())?;
        self.read("file_times_of", |store| {
            let mut unread = Vec::new();
            let times = super::file_times::file_times(store, files, &mut unread);
            self.meet(unread);
            times
        }).map_err(|e| self.failure("file_times_of", e))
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
    pub(crate) fn registrations_where(&self, store: &dyn RowStore, test: &str, sets: &mut SetCache) -> Result<Registrations, DbError> {
        let mut out = Registrations::default();
        let which = |table| eq(table, "test", test);
        let rows = crate::observed::observation_rows(store, &[test])?.remove(test).unwrap_or_default();
        let registrations = store.query("registrations", Some(&which("registrations")), &[], None, None).map_err(Db::kit)?;
        let times = key_times(&rows);
        let (groups, unread) = crate::observed::keyless(&rows, &times);
        if !unread.is_empty() { out.unread.insert(test.into(), unread); }
        let direct = store.query("registration_rows", Some(&which("registration_rows")), &[], None, None).map_err(Db::kit)?;
        let (direct, broken, mut damage) = direct_rows(test, &direct);
        for (key, rows) in direct { out.by_test.entry(test.into()).or_default().insert(key, rows.into()); }
        let mut gone = self.apply_links(store, test, sets, &mut out)?;
        gone.extend(broken.into_iter().filter(|key| !out.by_test.get(test).is_some_and(|keys| keys.contains_key(key))).map(|key| (test.into(), key)));
        out.by_test.iter().for_each(|(owner, keys)| keys.values().for_each(|rows| self.name_old_startups(owner, rows)));
        let mut latest = super::latest_registration::LatestRegistration::default();
        let mut lost = crate::observed::keyless_missing(&groups);
        let mut cutoff = None;
        for row in &registrations {
            let Err(mut reason) = row.text_in("key", "key") else { continue };
            if let Err(error) = row.int_in("time", "time") { reason.push_str(&format!("; {error}")); }
            damage.push(unread_registration(row, test, &reason));
            cutoff = cutoff.max(Some(newest_time(row)));
        }
        lost.extend(times.iter().filter(|(_, time)| time.is_some() && made_missing(**time, cutoff)).map(|(key, _)| key.as_str()));
        let mut records: Vec<_> = lost.iter().map(|key| (key.to_string(), None, Some(UNREADABLE_KEY.into()))).collect();
        let mut cleared = HashSet::new();
        for row in &registrations {
            let Ok(key) = row.text_in("key", "key") else { continue };
            let pair = (test.to_owned(), key.to_owned());
            let time = times.get(key).copied().flatten();
            if time.is_some() && !out.by_test.get(test).is_some_and(|keys| keys.contains_key(key)) { gone.insert(pair.clone()); }
            let duration = time.map_or(Ok(None), |_| crate::observed::duration_of(row));
            let damaged = duration.as_ref().err().cloned();
            damage.extend(damaged.as_deref().map(|reason| unread_registration(row, test, reason)));
            let reason = if unreadable_time(time, row) { Some(UNREADABLE_TIME.into()) }
                else if gone.contains(&pair) { Some(UNREADABLE_INPUTS.into()) } else { damaged };
            if time.is_none() && reason.is_none() { cleared.insert(key.to_owned()); continue; }
            let missing = reason.is_some() || lost.contains(key);
            records.push((key.to_owned(), time, reason));
            let Some(time) = time else { continue };
            let newest = if missing { Newest::Unusable(key.into()) } else { Newest::Usable(key.into()) };
            latest.consider(time, newest, duration);
        }
        self.meet(damage);
        latest.record_latest(&mut out, test);
        record_missing(&mut out, test, gone, records, &cleared);
        Ok(out)
    }
    fn apply_links(&self, store: &dyn RowStore, test: &str, sets: &mut SetCache, out: &mut Registrations) -> Result<HashSet<(String, String)>, DbError> {
        let mut gone = HashSet::new();
        for (owner, key, digest) in self.links_of(store, "test", test, None)? {
            if let Some(inputs) = digest.map_or(Ok(None), |id| sets.rows(self, store, &id))? {
                out.by_test.entry(owner).or_default().insert(key, inputs);
                continue;
            }
            if let Some(keys) = out.by_test.get_mut(&owner) { keys.remove(&key); }
            out.by_test.retain(|_, keys| !keys.is_empty());
            gone.insert((owner, key));
        }
        Ok(gone)
    }
}
pub(super) fn unread_registration(row: &StorageRow, test: &str, reason: &str) -> Unmet {
    unread_stored("registrations", ["test", "key"].map(|column| row.get(column).cloned()).into(), test, MISSING, reason)
}
fn direct_rows(test: &str, rows: &[StorageRow]) -> (HashMap<String, Vec<Row>>, HashSet<String>, Vec<Unmet>) {
    let (mut found, mut broken, mut damage, mut keyless) = (HashMap::<_, Vec<_>>::new(), HashSet::new(), Vec::new(), false);
    for row in rows {
        let key = row.text_in("key", "key");
        let input = || Ok::<_, String>(Row::new(row.text_in("kind", "kind")?, row.text_in("name", "name")?, row.text_in("hash", "hash")?));
        match key.clone().and_then(|key| Ok((key, input()?))) {
            Ok((key, input)) => found.entry(key.to_owned()).or_default().push(input),
            Err(reason) => {
                let key = key.ok();
                let identity = vec![Some(Text(test.into())), key.map(|key| Text(key.into()))];
                damage.push(unread_stored("registration_rows", identity, test, MISSING, &reason));
                keyless |= key.is_none();
                broken.extend(key.map(str::to_owned));
            }
        }
    }
    found.retain(|key, _| !keyless && !broken.contains(key));
    (found, broken, damage)
}

#[cfg(test)]
#[path = "registrations_tests.rs"]
mod tests;
