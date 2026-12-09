use std::path::PathBuf;

use super::layout::LOCK_FILE;
use super::Store;

impl Store {
    /// The folder's run lock, `.jin/lock`, taken by every run of a check that is not parallel (spec s11, those run
    /// one at a time per folder); a parallel run takes only its check's lock (`check_lock_path`).
    pub fn lock_path(&self) -> PathBuf {
        self.base.join(LOCK_FILE)
    }
}
