use crate::path_missing;

pub(crate) fn canonical_write(path: &std::path::Path) -> std::path::PathBuf {
    plain_path::canonical_or_named(path, path_missing).0
}
