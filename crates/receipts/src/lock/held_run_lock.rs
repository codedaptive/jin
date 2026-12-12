use std::path::PathBuf;

use super::LockHeld;

#[derive(Debug)]
pub(crate) struct HeldRunLock {
    pub(crate) held: LockHeld,
    pub(crate) holder: PathBuf,
}

impl Drop for HeldRunLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.holder);
    }
}
