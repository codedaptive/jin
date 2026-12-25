use super::inputs::{among, CHUNK};
use super::predicates::eq;
use super::usable_sets::usable_sets;
use super::Database;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use super::observed::key_times;
use super::observed::unreadable_time;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::{Newest, RecordTime};
use std::collections::{HashMap, HashSet};

type Candidates = (Option<RecordTime>, Vec<String>);

impl Database {
    pub(super) fn latest_keys_in(
        &self, store: &dyn RowStore, tests: &[&str],
    ) -> Result<HashMap<String, Newest>, DbError> {
        let mut best = HashMap::new();
        let mut unusable = HashMap::new();
        for chunk in tests.chunks(CHUNK) {
            select_chunk(store, chunk, &mut best, &mut unusable)?;
        }
        if !best.is_empty() {
            let mut selected = Vec::new();
            let owners: Vec<_> = best.keys().map(String::as_str).collect();
            for batch in owners.chunks(CHUNK) {
                let keys: Vec<_> = batch.iter().flat_map(|owner| &best[*owner].1).map(String::as_str).collect();
                for chunk in keys.chunks(CHUNK) {
                    let which = StoragePredicate::And(vec![
                        eq("input_links", "scope", "test"),
                        among("input_links", "owner", batch),
                        among("input_links", "key", chunk),
                    ]);
                    let links = store.query_projected("input_links", &["owner", "key", "digest"], Some(&which), &[], None, None)
                        .map_err(Db::kit)?;
                    selected.extend(links.into_iter().filter_map(|link| {
                        let owner = text_of(&link, "owner");
                        let (_, keys) = best.get(&owner)?;
                        let key = text_of(&link, "key");
                        keys.contains(&key).then(|| ((owner, key), text_of(&link, "digest")))
                    }));
                }
            }
            let digests: HashSet<_> = selected.iter().map(|(_, digest)| digest.as_str()).collect();
            let usable = usable_sets(store, &digests.into_iter().collect::<Vec<_>>())?;
            for ((test, key), _) in selected.into_iter().filter(|(_, digest)| !usable.contains(digest)) {
                unusable.entry(test).or_insert_with(Vec::new).push(key);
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
    unusable: &mut HashMap<String, Vec<String>>,
) -> Result<(), DbError> {
    let observations = super::observed::observation_rows(store, chunk)?;
    let which = among("registrations", "test", chunk);
    let registrations = store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)?;
    let mut by_test = HashMap::new();
    for row in &registrations {
        by_test.entry(text_of(row, "test")).or_insert_with(Vec::new).push(row);
    }
    for (test, rows) in by_test {
        let obs = observations.get(&test).map(Vec::as_slice).unwrap_or_default();
        let times = key_times(obs);
        let lost = super::observed::keyless_missing(&super::observed::keyless(obs, &times).0);
        let mut candidates = Candidates::default();
        let mut flagged = HashSet::new();
        for row in rows {
            let key = text_of(row, "key");
            let Some(time) = times.get(&key).copied().flatten() else { continue };
            if unreadable_time(Some(time), row) || lost.contains(key.as_str()) {
                flagged.insert(key.clone());
            }
            consider(&mut candidates, time, || key);
        }
        if candidates.0.is_none() { continue }
        for key in candidates.1.iter().filter(|key| flagged.contains(*key)) {
            unusable.entry(test.clone()).or_default().push(key.clone());
        }
        best.insert(test, candidates);
    }
    Ok(())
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
