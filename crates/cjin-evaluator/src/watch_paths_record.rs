use read_regular::PathShape;
use std::path::{Path, PathBuf};

impl super::watch_paths::WatchPaths<'_> {
    pub(super) fn record<T>(
        &self, paths: &[PathBuf], named: bool,
        is_mark: impl Fn(&Path) -> bool, project: impl Fn(&Path, String) -> T,
    ) -> Vec<T> {
        paths.iter()
            .filter(|path| !is_mark(path))
            .filter(|path| named || read_regular::shape(path) != PathShape::Directory)
            .filter_map(|path| self.relative(path, true).map(|rel| project(path, rel)))
            .collect()
    }
}
