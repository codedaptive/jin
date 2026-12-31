use super::inputs::{among, CHUNK};
use super::predicates::eq;
use super::usable_sets::usable_sets;
use super::Database;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::Newest;
use std::collections::{HashMap, HashSet};

type Candidates = (Option<i64>, Vec<String>);

impl Database {
    pub(super) fn latest_keys_among(&self, tests: &[String]) -> Result<HashMap<String, Newest>, String> {
        self.read("latest_keys", |store| {
            let names: HashSet<_> = tests.iter().map(String::as_str).collect();
            let mut latest = HashMap::new();
            for chunk in names.into_iter().collect::<Vec<_>>().chunks(CHUNK) {
                latest.extend(self.latest_keys_chunk(store, chunk)?);
            }
            Ok(latest)
        })
        .map_err(|e| self.failure("latest_keys", e))
    }

    pub(super) fn latest_keys_chunk(
        &self, store: &dyn RowStore, chunk: &[&str],
    ) -> Result<HashMap<String, Newest>, DbError> {
        let mut best = HashMap::new();
        let which = among("registrations", "test", chunk);
        for row in store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)? {
            consider(best.entry(text_of(&row, "test")).or_default(), int_of(&row, "time"), || text_of(&row, "key"));
        }
        let mut latest = HashMap::new();
        let unusable = self.unusable_winners(store, &best)?;
        for (test, (_, keys)) in best {
            if unusable.contains(&test) {
                latest.insert(test, Newest::Unusable);
            } else if let [key] = keys.as_slice() {
                latest.insert(test, Newest::Usable(key.clone()));
            }
        }
        Ok(latest)
    }

    fn unusable_winners(
        &self, store: &dyn RowStore, winners: &HashMap<String, Candidates>,
    ) -> Result<HashSet<String>, DbError> {
        if self.1 < super::links::LINKED || winners.is_empty() {
            return Ok(HashSet::new());
        }
        let owners: Vec<_> = winners.keys().map(String::as_str).collect();
        let keys: Vec<_> = winners.values().flat_map(|(_, keys)| keys).map(String::as_str).collect();
        let mut links = Vec::new();
        for chunk in keys.chunks(CHUNK) {
            let which = StoragePredicate::And(vec![
                eq("input_links", "scope", "test"),
                among("input_links", "owner", &owners),
                among("input_links", "key", chunk),
            ]);
            links.extend(store.query_projected("input_links", &["owner", "key", "digest"], Some(&which), &[], None, None)
                .map_err(Db::kit)?);
        }
        let selected: Vec<_> = links.into_iter().filter_map(|link| {
            let owner = text_of(&link, "owner");
            let (_, keys) = winners.get(&owner)?;
            keys.contains(&text_of(&link, "key")).then(|| (owner, text_of(&link, "digest")))
        }).collect();
        let digests: HashSet<_> = selected.iter().map(|(_, digest)| digest.as_str()).collect();
        let usable = usable_sets(store, &digests.into_iter().collect::<Vec<_>>(), self.1 >= super::INDEXED)?;
        Ok(selected.into_iter().filter(|(_, digest)| !usable.contains(digest)).map(|(test, _)| test).collect())
    }
}

fn consider(best: &mut Candidates, time: i64, key: impl FnOnce() -> String) {
    match best.0 {
        Some(t) if time == t => best.1.push(key()),
        Some(t) if time < t => {}
        _ => *best = (Some(time), vec![key()]),
    }
}

#[cfg(test)]
#[path = "latest_keys_tests.rs"]
mod tests;
