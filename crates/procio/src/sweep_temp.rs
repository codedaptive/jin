use std::fs;
use std::path::Path;

use crate::remove_entry::remove_entry;
use crate::stale::stale;
use crate::temp_name::temp_name;

pub fn sweep_temp(parent: &Path, prefix: &str, fields: usize) {
    let Ok(entries) = fs::read_dir(parent) else { return };
    for entry in entries.flatten() {
        let maker = entry.file_name().to_str().and_then(|name| temp_name(name, prefix, fields));
        let Some((pid, start)) = maker else { continue };
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) && stale(pid, start) {
            remove_entry(&entry.path(), true);
        }
    }
}
