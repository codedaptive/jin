use std::fs::canonicalize;
use std::path::{Path, PathBuf};

pub(crate) fn is_top(folder: &str, top: &Path) -> bool {
    canonical(Path::new(folder)) == canonical(top)
}

fn canonical(path: &Path) -> PathBuf {
    canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}
