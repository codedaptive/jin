use crate::real_paths::RealPaths;
use std::path::{Path, PathBuf};

impl RealPaths {
    pub(super) fn cached(&self, path: &Path) -> Option<PathBuf> {
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(result) = cache.get(path) {
            return result.clone();
        }
        let result = (self.resolve)(path);
        cache.insert(path.to_path_buf(), result.clone());
        result
    }
}
