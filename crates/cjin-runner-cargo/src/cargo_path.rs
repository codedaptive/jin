use read_regular::PathKind;
use std::io;
use std::path::{Path, PathBuf};

type Form = fn(&Path, fn(&io::Error) -> bool) -> io::Result<PathBuf>;

pub(super) fn cargo_path(path: &Path, form: Form) -> Result<PathBuf, String> {
    form(path, |error| PathKind::from(error) == PathKind::Absent)
        .map_err(|error| format!("unreadable {}: {error}", path.display()))
}

#[cfg(test)]
#[path = "cargo_path_tests.rs"]
mod tests;
