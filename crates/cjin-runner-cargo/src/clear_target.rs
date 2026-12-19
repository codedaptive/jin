use super::reserved::reserved;
use std::{fs, io, path::Path};

pub(super) fn clear_target(target: &Path) -> io::Result<()> {
    for entry in fs::read_dir(target)? {
        let entry = entry?;
        if reserved(&entry) {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    fs::remove_file(target.join(cjin_runner::FILLING))
}
