use std::path::PathBuf;

pub trait WatchRoots: Sync {
    fn watch_roots(&self, listing_roots: &[String], keep_going: &dyn Fn() -> bool) -> Vec<PathBuf>;
    fn listing_links(&self, root: &str, keep_going: &dyn Fn() -> bool) -> Vec<(PathBuf, PathBuf)>;
}
