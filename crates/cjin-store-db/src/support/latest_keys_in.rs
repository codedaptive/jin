use super::{chunk::CHUNK, predicates::eq, usable_sets::usable_sets};
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::observed::{key_times, keyless, keyless_missing, newest_time, observation_rows, output_rows, output_text, unreadable_time};
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};
use cjin_store::{made_missing, test_kind, Newest, RecordTime, RunnerKinds};
use std::collections::{HashMap, HashSet};

#[path = "registration_rows.rs"]
mod registration_rows;
#[path = "selected_links.rs"]
mod selected_links;
use self::{registration_rows::registration_rows, selected_links::selected_links};

type Candidates = (Option<RecordTime>, Vec<String>);

impl Database {
    pub(crate) fn latest_keys_in(&self, store: &dyn RowStore, tests: &[&str]) -> Result<HashMap<String, Newest>, DbError> {
        let mut best = HashMap::new();
        let mut unusable = HashMap::new();
        for chunk in tests.chunks(CHUNK) {
            self.meet(select_chunk(store, chunk, &mut best, &mut unusable, &self.8)?);
        }
        if best.is_empty() { return Ok(HashMap::new()) }
        let (selected, unread) = selected_links(store, &best)?;
        self.meet(unread);
        let digests: HashSet<_> = selected.iter().filter_map(|(_, digest)| digest.as_deref()).collect();
        let usable = usable_sets(store, &digests.into_iter().collect::<Vec<_>>())?;
        for ((test, key), digest) in selected {
            if digest.is_none_or(|digest| !usable.contains(&digest)) {
                unusable.entry(test).or_default().push(key);
            }
        }
        Ok(best.into_iter().filter_map(|(test, (_, keys))| {
            if let Some(key) = unusable.remove(&test).and_then(|keys| keys.into_iter().min()) {
                Some((test, Newest::Unusable(key)))
            } else if let [key] = keys.as_slice() {
                Some((test, Newest::Usable(key.clone())))
            } else {
                None
            }
        }).collect())
    }
}

fn select_chunk(
    store: &dyn RowStore, chunk: &[&str], best: &mut HashMap<String, Candidates>,
    unusable: &mut HashMap<String, Vec<String>>, kinds: &RunnerKinds,
) -> Result<Vec<Unmet>, DbError> {
    let observations = observation_rows(store, chunk)?;
    let mut unread = Vec::new();
    for (test, rows) in registration_rows(store, chunk)? {
        let obs = observations.get(&test).map(Vec::as_slice).unwrap_or_default();
        let (newest, mut lost, mut damage) = candidates(&test, obs, &rows, &mut unread);
        damage.sort_by_key(|(time, _)| std::cmp::Reverse(*time));
        if !damage.is_empty() && newest.0.is_some() {
            let results = result_times(store, &test, test_kind(kinds, &test))?;
            let mut named = 0;
            for key in &newest.1 {
                let time = results.get(key).copied().flatten();
                let count = damage.partition_point(|(at, _)| made_missing(time, Some(*at)));
                if count > 0 { lost.push(key.clone()); }
                named = named.max(count);
            }
            damage.truncate(named);
        }
        unread.extend(damage.into_iter().map(|(_, issue)| issue));
        if newest.0.is_none() { continue }
        if !lost.is_empty() { unusable.insert(test.clone(), lost); }
        best.insert(test, newest);
    }
    Ok(unread)
}

fn result_times(store: &dyn RowStore, test: &str, kind: Option<&str>) -> Result<HashMap<String, Option<RecordTime>>, DbError> {
    let columns = ["key", "time", "forgotten", "outcome", "serial"];
    let which = eq("observations", "test", test);
    let mut results = Vec::new();
    for row in store.query_projected("observations", &columns, Some(&which), &[], None, None).map_err(Db::kit)? {
        let Ok(outcome) = row.text_in("outcome", "outcome") else { continue };
        let output = || {
            let Ok(serial) = row.int_in("serial", "serial") else { return Ok::<_, DbError>(None) };
            let outputs = output_rows(store, std::slice::from_ref(&row))?;
            Ok(output_text(outputs.get(&serial)).ok().map(str::to_owned))
        };
        if !cjin_rows::earlier_skip(kind, outcome, test, output)? { results.push(row); }
    }
    Ok(key_times(&results))
}

fn candidates(
    test: &str, obs: &[StorageRow], rows: &[StorageRow], unread: &mut Vec<Unmet>,
) -> (Candidates, Vec<String>, Vec<(RecordTime, Unmet)>) {
    let times = key_times(obs);
    let mut lost = keyless_missing(&keyless(obs, &times).0);
    let mut best = Candidates::default();
    let mut damage = Vec::new();
    for row in rows {
        let key = match row.text_in("key", "key") {
            Ok(key) => key,
            Err(mut reason) => {
                if let Err(error) = row.int_in("time", "time") { reason.push_str(&format!("; {error}")); }
                damage.push((newest_time(row), super::registrations::unread_registration(row, test, &reason)));
                continue;
            }
        };
        let Some(time) = times.get(key).copied().flatten() else { continue };
        if unreadable_time(Some(time), row) { lost.insert(key); }
        if let Err(reason) = crate::observed::duration_of(row) {
            unread.push(super::registrations::unread_registration(row, test, &reason));
            lost.insert(key);
        }
        consider(&mut best, time, || key.to_owned());
    }
    let unusable = best.1.iter().filter(|key| lost.contains(key.as_str())).cloned().collect();
    (best, unusable, damage)
}

fn consider(best: &mut Candidates, time: RecordTime, key: impl FnOnce() -> String) {
    match best.0 {
        Some(t) if time == t => best.1.push(key()),
        Some(t) if time < t => {}
        _ => *best = (Some(time), vec![key()]),
    }
}

#[cfg(test)]
#[path = "latest_keys_in_tests.rs"]
mod tests;
