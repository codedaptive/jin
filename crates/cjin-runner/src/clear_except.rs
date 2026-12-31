use crate::FILLING;
use std::{fs, io, path::Path};

pub fn clear_except(path: &Path, keep: &[&str]) -> io::Result<()> {
    let mut whole = true;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == FILLING || keep.iter().any(|&kept| name == kept) {
            continue;
        }
        whole &= procio::remove_entry(&entry.path(), entry.file_type()?.is_dir());
    }
    if !whole {
        return Ok(());
    }
    fs::remove_file(path.join(FILLING))
}
