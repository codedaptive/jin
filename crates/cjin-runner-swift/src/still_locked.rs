use std::{fs, path::Path};

pub(crate) fn still_locked(path: &Path, file: &fs::File) -> bool {
    let (Ok(current), Ok(opened)) = (fs::symlink_metadata(path), file.metadata()) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        (current.dev(), current.ino()) == (opened.dev(), opened.ino())
    }
    #[cfg(not(unix))]
    {
        current.is_file() && current.created().is_ok_and(|time| opened.created().ok() == Some(time))
    }
}

#[cfg(test)]
#[path = "still_locked_tests.rs"]
mod tests;
