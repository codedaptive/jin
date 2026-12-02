use std::fs;
use std::io;
use std::path::Path;

/// Removes a file; one already gone is not an error, so clearing is safe to repeat and two callers clearing the
/// same file do not fail each other.
pub(super) fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
