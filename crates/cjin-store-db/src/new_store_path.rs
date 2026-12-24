use std::path::{Path, PathBuf};

pub(super) fn new_store_path(state: &Path, repository_id: &str) -> PathBuf {
    state.join(format!("{repository_id}.2.db"))
}
