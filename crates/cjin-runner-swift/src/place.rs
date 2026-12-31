use super::{TestBuilds, remove::remove};
use crate::{Record, caches::caches, evicted::evicted, place_failure::place_failure, unplaced_line::unplaced_line};
use std::{fs, path::Path, time::SystemTime};

impl TestBuilds {
    pub fn place(&self, root: &str, now: &Record) {
        let Some(commit) = &self.commit else { return };
        let dir = self.cache(root);
        cjin_runner::sweep_unplaced(&dir);
        let destination = dir.join(commit);
        if destination.exists() { return; }
        let slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        let Some(slot) = slots.get(root) else { return };
        let id = format!("{}-{}", std::process::id(), SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos());
        let temp = dir.join(format!(".tmp-{id}"));
        if fs::create_dir_all(&dir).is_err() { return; }
        let Ok(lock) = cjin_runner::SiblingLock::take(&temp) else { return };
        if fs::create_dir(&temp).is_err() { return; }
        if cjin_runner::clone_folder(&slot.path, &temp, &[".cjin-origin"]).is_err() {
            discard_copy(commit, &temp);
            return;
        }
        let mut failed = None;
        let walked = remove(&temp, &[], &[], true, &mut failed);
        if let Some((path, reason)) = place_failure(failed, walked) {
            let discard = procio::remove_entry_result(&temp, true);
            procio::note_line(unplaced_line(commit, &path, &reason, discard.as_ref().err().map(|e| (temp.as_path(), e))));
            return;
        }
        let record = Record { commit: commit.clone(), ..now.clone() };
        if fs::write(temp.join(".cjin-origin"), record.to_json())
            .and_then(|_| fs::rename(&temp, destination)).is_err()
        {
            discard_copy(commit, &temp);
            return;
        }
        drop(lock);
        trim(&dir);
    }
}

fn discard_copy(commit: &str, temp: &Path) {
    if let Err(error) = procio::remove_entry_result(temp, true) {
        procio::note_line(unplaced_line(commit, temp, &error, None));
    }
}

fn trim(dir: &Path) {
    for name in evicted(&caches(dir), 3) {
        procio::note_removal(&dir.join(&name), procio::remove_folder(dir, &name));
    }
}
