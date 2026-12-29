use super::among::among;
use super::chunk::CHUNK;
use super::predicates::eq;
use super::usable_sets::usable_sets;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use crate::observed::key_times;
use crate::observed::unreadable_time;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::{Newest, RecordTime};
use std::collections::{HashMap, HashSet};

type Candidates = (Option<RecordTime>, Vec<String>);
type SelectedLink = ((String, String), Option<String>);

impl Database {
    pub(crate) fn latest_keys_in(
        &self, store: &dyn RowStore, tests: &[&str],
    ) -> Result<HashMap<String, Newest>, DbError> {
        let mut best = HashMap::new();
        let mut unusable = HashMap::new();
        for chunk in tests.chunks(CHUNK) {
            select_chunk(store, chunk, &mut best, &mut unusable)?;
        }
        if !best.is_empty() {
            let (selected, unread) = selected_links(store, &best)?;
            self.meet(unread);
            let digests: HashSet<_> = selected.iter().filter_map(|(_, digest)| digest.as_deref()).collect();
            let usable = usable_sets(store, &digests.into_iter().collect::<Vec<_>>())?;
            for ((test, key), digest) in selected {
                if !digest.is_some_and(|digest| usable.contains(&digest)) {
                    unusable.entry(test).or_insert_with(Vec::new).push(key);
                }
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

fn selected_links(
    store: &dyn RowStore, best: &HashMap<String, Candidates>,
) -> Result<(Vec<SelectedLink>, Vec<Unmet>), DbError> {
    let mut selected = Vec::new();
    let mut unread = Vec::new();
    let owners: Vec<_> = best.keys().map(String::as_str).collect();
    for batch in owners.chunks(CHUNK) {
        let keys: Vec<_> = batch.iter().flat_map(|owner| &best[*owner].1).map(String::as_str).collect();
        for chunk in keys.chunks(CHUNK) {
            let which = StoragePredicate::And(vec![
                eq("input_links", "scope", "test"),
                among("input_links", "owner", batch),
                among("input_links", "key", chunk),
            ]);
            let columns = ["scope", "owner", "key", "digest"];
            let links = store.query_projected("input_links", &columns, Some(&which), &[], None, None).map_err(Db::kit)?;
            for link in links {
                let (owner, key) = (text_of(&link, "owner"), text_of(&link, "key"));
                if !best.get(&owner).is_some_and(|(_, keys)| keys.contains(&key)) { continue }
                let digest = match link.text_in("digest", "digest") {
                    Ok(digest) => Some(digest.to_owned()),
                    Err(reason) => {
                        let identity = ["scope", "owner", "key"].map(|column| link.get(column).cloned());
                        unread.push(unread_input("input_links", identity.into(), &owner, &reason));
                        None
                    }
                };
                selected.push(((owner, key), digest));
            }
        }
    }
    Ok((selected, unread))
}

fn select_chunk(
    store: &dyn RowStore, chunk: &[&str], best: &mut HashMap<String, Candidates>,
    unusable: &mut HashMap<String, Vec<String>>,
) -> Result<(), DbError> {
    let observations = crate::observed::observation_rows(store, chunk)?;
    let which = among("registrations", "test", chunk);
    let registrations = store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)?;
    let mut by_test = HashMap::new();
    for row in &registrations {
        by_test.entry(text_of(row, "test")).or_insert_with(Vec::new).push(row);
    }
    for (test, rows) in by_test {
        let obs = observations.get(&test).map(Vec::as_slice).unwrap_or_default();
        let times = key_times(obs);
        let lost = crate::observed::keyless_missing(&crate::observed::keyless(obs, &times).0);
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
