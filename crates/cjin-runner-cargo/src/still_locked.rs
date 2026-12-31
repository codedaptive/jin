use std::fs::{self, File};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

pub(crate) fn still_locked(path: &Path, file: &File) -> bool {
    let Ok(opened) = file.metadata() else { return false };
    let Ok(current) = fs::symlink_metadata(path) else { return false };
    (opened.dev(), opened.ino()) == (current.dev(), current.ino())
}

#[cfg(test)]
#[path = "still_locked_tests.rs"]
mod tests;
