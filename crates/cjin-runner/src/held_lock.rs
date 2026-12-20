use std::fs::{File, TryLockError};

pub struct HeldLock {
    file: File,
}

impl HeldLock {
    pub fn hold(file: File) -> std::io::Result<Self> {
        file.lock()?;
        Ok(Self { file })
    }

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
