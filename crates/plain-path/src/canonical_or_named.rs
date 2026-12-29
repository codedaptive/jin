use crate::resolved::resolved;
use std::convert::Infallible;
use std::io;
use std::path::{Path, PathBuf};

pub fn canonical_or_named(path: &Path, missing: fn(&io::Error) -> bool) -> (PathBuf, bool) {
    resolved(path, missing, Path::canonicalize, |_| Ok::<(), Infallible>(()))
        .unwrap_or_else(|never| match never {})
}
