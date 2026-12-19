use crate::real_paths::RealPaths;
use std::path::{Path, PathBuf};

impl RealPaths {
    pub(super) fn get(&self, path: &Path) -> Option<PathBuf> {
        if self.linked(path)? {
            return self.cached(path);
        }
        match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => Some(self.cached(parent)?.join(name)),
            _ => self.cached(path),
        }
    }
}
