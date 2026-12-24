use super::TestBuilds;
use crate::{Record, caches::caches, evicted::evicted};
use std::{fs, io::Write, path::Path, time::SystemTime};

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
            if let Err(error) = procio::remove_scratch_home(&temp) {
                let _ = writeln!(std::io::stderr(), "could not remove {}: {error}", temp.display());
            }
            return;
        };
        let record = Record { commit: commit.clone(), ..now.clone() };
        let result = cjin_runner::clone_folder(&slot.path, &temp, &[".cjin-lock", ".cjin-origin"])
            .and_then(|_| fs::write(temp.join(".cjin-origin"), record.to_json()))
            .and_then(|_| fs::rename(&temp, destination));
        if result.is_err() {
            if let Err(error) = procio::remove_scratch_home(&temp) {
                let _ = writeln!(std::io::stderr(), "could not remove {}: {error}", temp.display());
            }
            return;
        }
        trim(&dir);
    }
}

fn trim(dir: &Path) {
    for name in evicted(&caches(dir), 3) {
        if let Err(error) = procio::remove_folder(dir, &name) {
            let _ = writeln!(std::io::stderr(), "could not remove {}: {error}", dir.join(&name).display());
        }
    }
}
