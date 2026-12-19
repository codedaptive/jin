use super::inputs::{among, CHUNK};
use super::Database;
use ccsrv_db::{int_of, text_of, Db};
use std::collections::{HashMap, HashSet};

impl Database {
    pub(super) fn latest_keys_among(&self, tests: &[String]) -> Result<HashMap<String, String>, String> {
        self.read("latest_keys", |store| {
            let names: HashSet<_> = tests.iter().map(String::as_str).collect();
            let mut latest = HashMap::new();
            for chunk in names.into_iter().collect::<Vec<_>>().chunks(CHUNK) {
                let which = among("registrations", "test", chunk);
                for row in store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)? {
                    let best = latest.entry(text_of(&row, "test")).or_default();
                    consider(best, int_of(&row, "time"), || text_of(&row, "key"));
                }
            }
            Ok(latest.into_iter().filter_map(|(test, (_, key))| key.map(|k| (test, k))).collect())
        })
        .map_err(|e| self.failure("latest_keys", e))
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
