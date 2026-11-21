use std::path::PathBuf;

use super::layout::LOCK_FILE;
use super::Store;

impl Store {
    /// The file the run lock is taken on: `.tensile/lock` (spec s11, one run at a time per folder).
    pub fn lock_path(&self) -> PathBuf {
        self.base.join(LOCK_FILE)
    }
}
