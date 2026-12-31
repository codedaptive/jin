use crate::{is_run_name::is_run_name, SiblingLock};
use std::{fs, path::Path};

pub fn sweep_dead(parent: &Path, prefix: &str) {
    let Ok(entries) = fs::read_dir(parent) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            if procio::old_name(name)
                .is_some_and(|(inner, pid, nanos)| is_run_name(inner, prefix) && procio::stale(pid, nanos))
            {
                procio::remove_entry(&entry.path(), true);
            }
        } else if kind.is_file() {
            let Some(stem) = name.strip_suffix(".cjin-lock") else { continue };
            if !stem.is_empty() && stem.starts_with(prefix) && !stem.starts_with(".old-") {
                remove_unheld(parent, stem);
            }
        }
    }
}

fn remove_unheld(parent: &Path, name: &str) {
    let folder = parent.join(name);
    let Some(lock) = SiblingLock::existing(&folder) else { return };
    if folder.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        procio::note_removal(&folder, procio::remove_folder(parent, name));
    }
    drop(lock);
}
