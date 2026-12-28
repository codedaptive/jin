use super::{once_each::once_each, reached::Reached, Evaluator};
use cjin_rows::OUT;
use read_regular::PathShape;
use std::collections::BTreeMap;

impl Evaluator {
    pub(super) fn walk_outside(&self) {
        let mut walks = BTreeMap::new();
        let mut candidates = Vec::new();
        for entry in &self.outside {
            if read_regular::shape(entry) != PathShape::Directory {
                continue;
            }
            let key = entry.canonicalize().unwrap_or_else(|_| entry.clone());
            walks.entry(key).or_insert_with_key(|path| {
                let (hash, files) = self.outside_walk(path);
                candidates.extend(files);
                hash
            });
        }
        for entry in self.entries.iter().filter(|entry| read_regular::shape(entry) != PathShape::Directory) {
            let name = super::canonical::canonical(entry);
            let links = usize::from(entry.symlink_metadata().is_ok_and(|metadata| metadata.is_symlink()));
            let key = entry.canonicalize().unwrap_or_else(|_| name.clone());
            candidates.push(Reached { name, links, key });
        }
        *self.walks.lock().unwrap_or_else(|e| e.into_inner()) = walks;
        *self.outside_files.lock().unwrap_or_else(|e| e.into_inner()) = once_each(candidates);
        for rows in self.cache.lock().unwrap_or_else(|e| e.into_inner()).values_mut() {
            rows.retain(|key, _| key.0 != OUT);
        }
    }
}
