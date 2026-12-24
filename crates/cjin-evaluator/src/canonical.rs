use std::path::{Path, PathBuf};
pub(super) fn canonical(path: &Path) -> PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => {
            // A removed scratch directory can follow a symlink or ".." in a relative read.
            for dir in parent.ancestors() {
                if let Ok(real) = dir.canonicalize() {
                    return real.join(parent.strip_prefix(dir).unwrap()).join(name);
                }
                if !parent.components().any(|c| c == std::path::Component::ParentDir) {
                    break;
                }
            }
            path.to_owned()
        },
        _ => path.to_path_buf(),
    }
}
