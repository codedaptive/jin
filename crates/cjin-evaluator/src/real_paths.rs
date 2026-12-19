use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

type Probe<T> = Box<dyn Fn(&Path) -> Option<T> + Send + Sync>;

pub(super) struct RealPaths {
    resolve: Probe<PathBuf>,
    link: Probe<bool>,
    cache: Mutex<HashMap<PathBuf, Option<PathBuf>>>,
}

impl RealPaths {
    pub(super) fn new(
        resolve: impl Fn(&Path) -> Option<PathBuf> + Send + Sync + 'static,
        link: impl Fn(&Path) -> Option<bool> + Send + Sync + 'static,
    ) -> Self {
        Self { resolve: Box::new(resolve), link: Box::new(link), cache: Mutex::new(HashMap::new()) }
    }

    pub(super) fn on_disk() -> Self {
        Self::new(
            |p| p.canonicalize().ok(),
            |p| std::fs::symlink_metadata(p).ok().map(|m| m.file_type().is_symlink()),
        )
    }

    pub(super) fn get(&self, path: &Path) -> Option<PathBuf> {
        if (self.link)(path)? {
            return self.cached(path);
        }
        match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => Some(self.cached(parent)?.join(name)),
            _ => self.cached(path),
        }
    }

    fn cached(&self, path: &Path) -> Option<PathBuf> {
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(result) = cache.get(path) {
            return result.clone();
        }
        let result = (self.resolve)(path);
        cache.insert(path.to_path_buf(), result.clone());
        result
    }
}
