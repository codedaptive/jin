use crate::HeldLock;
use std::{fs, io::Write, path::Path};

pub fn sweep_dead(parent: &Path, prefix: &str) {
    let Ok(entries) = fs::read_dir(parent) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if !name.starts_with(prefix) || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let path = entry.path().join(".cjin-lock");
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            continue;
        }
        let Ok(file) = fs::File::options().read(true).write(true).open(path) else { continue };
        if let Ok(_lock) = HeldLock::try_hold(file) {
            if let Err(error) = procio::remove_folder(parent, name) {
                let _ = writeln!(std::io::stderr(), "could not remove {}: {error}", entry.path().display());
            }
        }
    }
}

#[cfg(test)]
#[path = "sweep_dead_tests.rs"]
mod tests;
