use read_regular::PathKind;

pub(super) fn path_missing(error: &std::io::Error) -> bool {
    PathKind::from(error) == PathKind::Absent
}

pub(crate) fn canonical_write(path: &std::path::Path) -> std::path::PathBuf {
    plain_path::canonical_or_named(path, path_missing).0
}
