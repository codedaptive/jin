use crate::{is_run_name::is_run_name, HeldLock};
use std::{fs, path::Path};

pub fn sweep_dead(parent: &Path, prefix: &str) {
    let Ok(entries) = fs::read_dir(parent) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        if name.starts_with(".old-") {
            if procio::old_name(name)
                .is_some_and(|(inner, pid, nanos)| is_run_name(inner, prefix) && procio::stale(pid, nanos))
            {
                procio::remove_entry(&entry.path(), true);
            }
        } else if name.starts_with(prefix) {
            remove_unheld(parent, name);
        }
    }
}

fn remove_unheld(parent: &Path, name: &str) {
    let folder = parent.join(name);
    let path = folder.join(".cjin-lock");
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return;
    }
    let Ok(file) = fs::File::options().read(true).write(true).open(path) else { return };
    if let Ok(lock) = HeldLock::try_hold(file) {
        drop(lock);
        procio::note_removal(&folder, procio::remove_folder(parent, name));
    }
}
