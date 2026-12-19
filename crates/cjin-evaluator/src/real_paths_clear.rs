use crate::real_paths::RealPaths;

impl RealPaths {
    pub(super) fn clear(&self) {
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}
