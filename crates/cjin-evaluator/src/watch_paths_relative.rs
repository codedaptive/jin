use std::path::Path;

impl super::watch_paths::WatchPaths<'_> {
    pub(super) fn relative(&self, path: &Path, include_cache_dir: bool) -> Option<String> {
        self.roots.iter().find_map(|root| super::relevant(root, path, self.tracked, include_cache_dir))
    }
}
