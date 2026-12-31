use read_regular::PathKind;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

use crate::remove_entry::remove_entry;

pub fn remove_folder(parent: &Path, name: &str) -> io::Result<()> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let old = parent.join(format!(".old-{name}-{}-{nanos}", std::process::id()));
    match fs::rename(parent.join(name), &old) {
        Err(error) if PathKind::from(&error) == PathKind::Absent => Ok(()),
        Err(error) => Err(error),
        Ok(()) => {
            remove_entry(&old, true);
            Ok(())
        }
    }
}
