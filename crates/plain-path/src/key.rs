use crate::canonical;
use crate::keyed::keyed;
use std::io;
use std::path::{Path, PathBuf};

pub fn key(path: &Path, missing: fn(&io::Error) -> bool) -> io::Result<PathBuf> {
    keyed(path, |part| canonical(part, missing))
}

#[cfg(test)]
#[path = "key_tests.rs"]
mod tests;
