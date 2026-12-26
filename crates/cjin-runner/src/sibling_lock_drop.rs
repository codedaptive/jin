use crate::SiblingLock;
use std::{fs, io};

impl Drop for SiblingLock {
    fn drop(&mut self) {
        drop(self.held.take());
        if self.folder.symlink_metadata().is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
            let _ = fs::remove_file(&self.path);
        }
    }
}
