use std::fs;
use std::io;
use std::path::Path;

use crate::is_gone::is_gone;
use crate::remove_scratch_home::remove_scratch_home;

pub fn remove_entry_result(path: &Path, folder: bool) -> io::Result<()> {
    let removed = if folder { remove_scratch_home(path) } else { fs::remove_file(path) };
    match removed {
        Err(error) if is_gone(path, &error) => Ok(()),
        other => other,
    }
}
