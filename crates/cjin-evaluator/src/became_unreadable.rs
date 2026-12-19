use std::io::ErrorKind;
use std::path::Path;

pub(super) fn became_unreadable(path: &Path, meta: &std::fs::Metadata) -> bool {
    if meta.is_dir() {
        std::fs::read_dir(path).is_err_and(|e| e.kind() == ErrorKind::PermissionDenied)
    } else {
        std::fs::File::open(path).is_err_and(|e| e.kind() == ErrorKind::PermissionDenied)
    }
}
