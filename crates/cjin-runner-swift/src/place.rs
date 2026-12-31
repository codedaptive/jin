use super::TestBuilds;
use crate::{Record, caches::caches, evicted::evicted};
use std::{fs, path::Path};

impl TestBuilds {
    pub fn place(&self, root: &str, now: &Record) {
        let Some(commit) = &self.base else { return };
        if self.cache(root).join(commit).exists() { return; }
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        let Some(slot) = slots.get_mut(root) else { return };
        slot.pending = Some(Record { commit: commit.clone(), ..now.clone() });
    }
}

pub(super) fn trim(dir: &Path, id: &str) {
    for name in evicted(&caches(dir), 3) {
        let old = dir.join(format!(".old-{id}-{name}"));
        if fs::rename(dir.join(name), &old).is_ok() {
            let _ = fs::remove_dir_all(old);
        }
    }
}
