use super::Evaluator;
use cjin_rows::OUT;
use read_regular::PathShape;
use std::collections::BTreeMap;

impl Evaluator {
    pub(super) fn walk_outside(&self) {
        let mut walks = BTreeMap::new();
        for entry in &self.outside {
            if !matches!(read_regular::shape(entry), PathShape::Directory) {
                continue;
            }
            let key = entry.canonicalize().unwrap_or_else(|_| entry.clone());
            walks.entry(key).or_insert_with_key(|path| self.outside_walk(path));
        }
        *self.walks.lock().unwrap_or_else(|e| e.into_inner()) = walks;
        for rows in self.cache.lock().unwrap_or_else(|e| e.into_inner()).values_mut() {
            rows.retain(|key, _| key.0 != OUT);
        }
    }
}
