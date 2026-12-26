use crate::{cache_name, HeldLock};
use std::{fs, path::Path};

pub fn sweep_unplaced(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let name = entry.file_name();
        if name.as_encoded_bytes().starts_with(b".tmp-") {
            let Ok(lock) = fs::File::open(entry.path().join(".cjin-lock")) else { continue };
            if let Ok(held) = HeldLock::try_hold(lock) {
                drop(held);
                procio::remove_entry(&entry.path(), true);
            }
        } else if name
            .to_str()
            .and_then(procio::old_name)
            .is_some_and(|(inner, pid, nanos)| cache_name(inner) && procio::stale(pid, nanos))
        {
            procio::remove_entry(&entry.path(), true);
        }
    }
}
