use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

type Probe<T> = Box<dyn Fn(&Path) -> Option<T> + Send + Sync>;

pub(super) struct RealPaths {
    pub(super) resolve: Probe<PathBuf>,
    pub(super) link: Probe<bool>,
    pub(super) links: Mutex<HashMap<PathBuf, Option<bool>>>,
    pub(super) cache: Mutex<HashMap<PathBuf, Option<PathBuf>>>,
}

impl RealPaths {
    pub(super) fn new(
        resolve: impl Fn(&Path) -> Option<PathBuf> + Send + Sync + 'static,
        link: impl Fn(&Path) -> Option<bool> + Send + Sync + 'static,
    ) -> Self {
        Self {
            resolve: Box::new(resolve),
            link: Box::new(link),
            links: Mutex::new(HashMap::new()),
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub(super) fn on_disk() -> Self {
        Self::new(
            |p| p.canonicalize().ok(),
            |p| std::fs::symlink_metadata(p).ok().map(|m| m.file_type().is_symlink()),
        )
    }
}
