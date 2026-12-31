use crate::{cache_name, SiblingLock};
use std::{fs, path::Path};

pub fn sweep_unplaced(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            if procio::old_name(name)
                .is_some_and(|(inner, pid, nanos)| cache_name(inner) && procio::stale(pid, nanos))
            {
                procio::remove_entry(&entry.path(), true);
            }
        } else if kind.is_file() {
            let Some(stem) = name.strip_suffix(".cjin-lock") else { continue };
            if stem.starts_with(".tmp-") {
                remove_unheld(&dir.join(stem));
            }
        }
    }
}

fn remove_unheld(folder: &Path) {
    let Some(lock) = SiblingLock::existing(folder) else { return };
    if folder.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        procio::remove_entry(folder, true);
    }
    drop(lock);
}
