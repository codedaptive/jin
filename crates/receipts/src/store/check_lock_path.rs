use std::path::PathBuf;

use crate::directory::check_folder_name;

use super::layout::LOCKS;
use super::Store;

impl Store {
    /// The file a run of `check_id` takes its lock on, `.jin/locks/<check folder>` (`check_folder_name`), so two
    /// runs of one check never overlap, parallel or not (spec s11).
    pub fn check_lock_path(&self, check_id: &str) -> PathBuf {
        self.base.join(LOCKS).join(check_folder_name(check_id))
    }
}
