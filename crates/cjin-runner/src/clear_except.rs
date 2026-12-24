use crate::FILLING;
use std::{fs, io, path::Path};

pub fn clear_except(path: &Path, keep: &[&str]) -> io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == FILLING || keep.iter().any(|&kept| name == kept) {
            continue;
        }
        if entry.file_type()?.is_dir() {
            procio::remove_scratch_home(&entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    fs::remove_file(path.join(FILLING))
}
