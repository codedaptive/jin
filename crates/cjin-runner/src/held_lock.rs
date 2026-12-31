use std::fs::{File, TryLockError};

pub struct HeldLock {
    file: File,
}

impl HeldLock {
    pub fn try_hold(file: File) -> Result<Self, TryLockError> {
        file.try_lock()?;
        Ok(Self { file })
    }
}

impl Drop for HeldLock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}
