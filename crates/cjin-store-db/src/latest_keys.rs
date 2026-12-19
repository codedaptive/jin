use super::inputs::{among, CHUNK};
use super::predicates::eq;
use super::usable_sets::usable_sets;
use super::Database;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::{int_of, text_of, Db, DbError};
use std::collections::{HashMap, HashSet};

impl Database {
    pub(super) fn latest_keys_among(&self, tests: &[String]) -> Result<HashMap<String, String>, String> {
        self.read("latest_keys", |store| {
            let names: HashSet<_> = tests.iter().map(String::as_str).collect();
            let mut latest = HashMap::new();
            for chunk in names.into_iter().collect::<Vec<_>>().chunks(CHUNK) {
                let gone = self.gone_keys(store, chunk)?;
                let which = among("registrations", "test", chunk);
                for row in store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)? {
                    let pair = (text_of(&row, "test"), text_of(&row, "key"));
                    if gone.contains(&pair) {
                        continue;
                    }
                    consider(latest.entry(pair.0).or_default(), int_of(&row, "time"), || pair.1);
                }
            }
            Ok(latest.into_iter().filter_map(|(test, (_, key))| key.map(|k| (test, k))).collect())
        })
        .map_err(|e| self.failure("latest_keys", e))
    }

    fn gone_keys(&self, store: &dyn RowStore, tests: &[&str]) -> Result<HashSet<(String, String)>, DbError> {
        if self.1 < super::INDEXED {
            return Ok(HashSet::new());
        }
        let which = StoragePredicate::And(vec![
            eq("input_links", "scope", "test"),
            among("input_links", "owner", tests),
        ]);
        let links = store.query_projected("input_links", &["owner", "key", "digest"], Some(&which), &[], None, None)
            .map_err(Db::kit)?;
        let digests: HashSet<_> = links.iter().map(|link| text_of(link, "digest")).collect();
        let usable = usable_sets(store, &digests.iter().map(String::as_str).collect::<Vec<_>>())?;
        Ok(links.iter().filter(|link| !usable.contains(&text_of(link, "digest")))
            .map(|link| (text_of(link, "owner"), text_of(link, "key"))).collect())
    }
}

fn consider(best: &mut (Option<i64>, Option<String>), time: i64, key: impl FnOnce() -> String) {
    match best.0 {
        Some(t) if time == t => best.1 = None,
        Some(t) if time < t => {}
        _ => *best = (Some(time), Some(key())),
    }
}

#[cfg(test)]
#[path = "latest_keys_tests.rs"]
mod tests;
