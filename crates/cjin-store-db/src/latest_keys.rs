use super::inputs::CHUNK;
use super::legacy_len::LegacyLen;
use super::Database;
use cjin_store::Newest;
use std::collections::{HashMap, HashSet};

impl Database {
    pub(super) fn latest_keys_among(&self, tests: &[String]) -> Result<HashMap<String, Newest>, String> {
        self.read("latest_keys", |store| {
            let names: HashSet<_> = tests.iter().map(String::as_str).collect();
            let mut latest = HashMap::new();
            let mut legacy = LegacyLen::default();
            for chunk in names.into_iter().collect::<Vec<_>>().chunks(CHUNK) {
                latest.extend(self.latest_keys_chunk(store, chunk, &mut legacy)?);
            }
            Ok(latest)
        })
        .map_err(|e| self.failure("latest_keys", e))
    }
}
