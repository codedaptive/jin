use super::store_path::store_path;
use std::path::{Path, PathBuf};

pub(super) fn new_store_path(state: &Path, repository_id: &str, number: u32) -> PathBuf {
    match number {
        1 => store_path(state, repository_id),
        _ => state.join(format!("{repository_id}.{number}.db")),
    }
}

#[cfg(test)]
#[path = "new_store_path_tests.rs"]
mod tests;
