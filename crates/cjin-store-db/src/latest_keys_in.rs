use super::inputs::{among, CHUNK};
use super::legacy_len::LegacyLen;
use super::predicates::eq;
use super::usable_sets::usable_sets;
use super::Database;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::Newest;
use std::collections::{HashMap, HashSet};

type Candidates = (Option<i64>, Vec<String>);

impl Database {
    pub(super) fn latest_keys_in(
        &self, store: &dyn RowStore, tests: &[&str],
    ) -> Result<HashMap<String, Newest>, DbError> {
        let mut best = HashMap::new();
        for chunk in tests.chunks(CHUNK) {
            let which = among("registrations", "test", chunk);
            for row in store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)? {
                consider(best.entry(text_of(&row, "test")).or_default(), int_of(&row, "time"), || text_of(&row, "key"));
            }
        }
        let mut unusable = HashSet::new();
        if self.1 >= super::links::LINKED && !best.is_empty() {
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
                        keys.contains(&text_of(&link, "key")).then(|| (owner, text_of(&link, "digest")))
                    }));
                }
            }
            let digests: HashSet<_> = selected.iter().map(|(_, digest)| digest.as_str()).collect();
            let usable = usable_sets(
                store,
                &digests.into_iter().collect::<Vec<_>>(),
                (self.1 < super::INDEXED).then_some(&mut LegacyLen::default()),
            )?;
            unusable.extend(selected.into_iter().filter(|(_, digest)| !usable.contains(digest)).map(|(test, _)| test));
        }
        Ok(best.into_iter().filter_map(|(test, (_, keys))| {
            if unusable.contains(&test) {
                Some((test, Newest::Unusable))
            } else if let [key] = keys.as_slice() {
                Some((test, Newest::Usable(key.clone())))
            } else {
                None
            }
        }).collect())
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
#[path = "latest_keys_in_tests.rs"]
mod tests;
