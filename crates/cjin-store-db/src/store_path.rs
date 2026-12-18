use std::path::{Path, PathBuf};

pub fn store_path(state: &Path, repository_id: &str) -> PathBuf {
    state.join(format!("{repository_id}.db"))
}
