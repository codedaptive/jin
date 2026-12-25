use crate::HeldLock;
use std::{fs, path::Path};

pub fn sweep_unplaced(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let bytes = name.as_encoded_bytes();
        if !bytes.starts_with(b".tmp-") && !bytes.starts_with(b".old-") {
            continue;
        }
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let Ok(lock) = fs::File::open(entry.path().join(".cjin-lock")) else { continue };
        if let Ok(_held) = HeldLock::try_hold(lock) {
            procio::remove_entry(&entry.path(), true);
        }
    }
}
