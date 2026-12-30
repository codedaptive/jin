use super::MissingStore;
use cjin_rows::WatchRoots;
use std::path::PathBuf;
use std::sync::OnceLock;

impl<'a> MissingStore<'a> {
    pub fn with_listing_watch(mut self, roots: &'a dyn WatchRoots, started_roots: &'a OnceLock<Vec<PathBuf>>) -> Self {
        self.listing_watch = Some((roots, started_roots));
        self
    }
}
