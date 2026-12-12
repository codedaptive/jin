use std::path::Path;

pub(crate) fn path_is_dir(path: &Path) -> Option<bool> {
    std::fs::metadata(path).ok().map(|meta| meta.is_dir())
}
