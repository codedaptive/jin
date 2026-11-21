//! RunScratch's drop: removing the run's folder when the run is done with it.
use super::run_scratch::RunScratch;
use std::fs;

impl Drop for RunScratch {
    /// A folder that cannot be removed is left in the temporary folder: a drop has no caller to tell.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}
