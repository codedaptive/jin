use crate::canonical_or_named;
use crate::keyed::keyed;
use std::convert::Infallible;
use std::io;
use std::path::{Path, PathBuf};

pub fn key_or_named(path: &Path, missing: fn(&io::Error) -> bool) -> (PathBuf, bool) {
    let mut unresolved = false;
    let found = keyed(path, |part| {
        let (parent, failed) = canonical_or_named(part, missing);
        unresolved = failed;
        Ok::<_, Infallible>(parent)
    })
    .unwrap_or_else(|never| match never {});
    (found, unresolved)
}

#[cfg(all(test, unix))]
#[path = "key_or_named_tests.rs"]
mod tests;
