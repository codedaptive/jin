use crate::real_paths::RealPaths;
use std::path::Path;

impl RealPaths {
    pub(super) fn linked(&self, path: &Path) -> Option<bool> {
        let mut links = self.links.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(result) = links.get(path) {
            return *result;
        }
        let result = (self.link)(path);
        links.insert(path.to_path_buf(), result);
        result
    }
}
