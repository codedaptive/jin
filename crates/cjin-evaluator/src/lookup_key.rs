use super::missing::missing;
use std::path::{Path, PathBuf};

pub(super) fn lookup_key(path: &Path) -> Result<PathBuf, PathBuf> {
    match plain_path::key_or_named(path, missing) {
        (found, false) => Ok(found),
        (partial, true) => Err(partial),
    }
}
