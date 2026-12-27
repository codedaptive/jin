use crate::folder_gone::folder_gone;
use crate::SiblingLock;
use std::fs;

impl Drop for SiblingLock {
    fn drop(&mut self) {
        drop(self.held.take());
        if self.folder.symlink_metadata().is_err_and(|e| folder_gone(&e)) {
            let _ = fs::remove_file(&self.path);
        }
    }
}
