use crate::resolved::resolved;
use std::io;
use std::path::{Path, PathBuf};

pub fn canonical(path: &Path, missing: fn(&io::Error) -> bool) -> io::Result<PathBuf> {
    resolved(path, missing, Path::canonicalize, Err).map(|(found, _)| found)
}

#[cfg(test)]
#[path = "canonical_tests.rs"]
mod tests;
