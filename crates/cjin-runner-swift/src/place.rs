use super::TestBuilds;
use crate::{Record, caches::caches, evicted::evicted};
use std::{fs, path::Path, time::SystemTime};

impl TestBuilds {
    pub fn place(&self, root: &str, now: &Record) {
        let Some(commit) = &self.base else { return };
        let dir = self.cache(root);
        cjin_runner::sweep_unplaced(&dir);
        let destination = dir.join(commit);
        if destination.exists() { return; }
        let slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        let Some(slot) = slots.get(root) else { return };
        let id = format!("{}-{}", std::process::id(), SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos());
        let temp = dir.join(format!(".tmp-{id}"));
        if fs::create_dir_all(&dir).and_then(|_| fs::create_dir(&temp)).is_err() { return; }
        let Ok(_lock) = cjin_runner::hold_copy(&temp) else {
            let _ = fs::remove_dir_all(temp);
            return;
        };
        let record = Record { commit: commit.clone(), ..now.clone() };
        let result = cjin_runner::clone_folder(&slot.path, &temp, &[".cjin-lock", ".cjin-origin"])
            .and_then(|_| fs::write(temp.join(".cjin-origin"), record.to_json()))
            .and_then(|_| fs::rename(&temp, destination));
        if result.is_err() {
            let _ = fs::remove_dir_all(temp);
            return;
        }
        trim(&dir, &id);
    }
}

fn trim(dir: &Path, id: &str) {
    for name in evicted(&caches(dir), 3) {
        let old = dir.join(format!(".old-{id}-{name}"));
        if fs::rename(dir.join(name), &old).is_ok() {
            let _ = fs::remove_dir_all(old);
        }
    }
}
