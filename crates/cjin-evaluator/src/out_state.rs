use super::{folder_state::folder_state, path_state::path_state};
use std::path::Path;

pub(super) fn out_state(path: &Path) -> String {
    if std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir()) {
        folder_state(path).0
    } else {
        path_state(path)
    }
}
