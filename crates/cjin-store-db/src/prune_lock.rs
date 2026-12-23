use super::Database;
use cjin_store::Unusable;
use std::fs::{File, TryLockError};

impl Database {
    pub(super) fn prune_lock(&self) -> Result<File, String> {
        let file = File::options().create(true).write(true).truncate(false)
            .open(self.0.path.with_extension("prune-lock"))
            .map_err(|e| self.failure("prune_all", e))?;
        const LOCK_TRIES: usize = 10;
        for attempt in 1..=LOCK_TRIES {
            match file.try_lock() {
                Ok(()) => return Ok(file),
                Err(TryLockError::Error(e)) => return Err(self.failure("prune_all", e)),
                Err(TryLockError::WouldBlock) if attempt == LOCK_TRIES => break,
                Err(TryLockError::WouldBlock) => std::thread::sleep(std::time::Duration::from_millis(1)),
            }
        }
        Err(self.3.mark(Unusable::new(Unusable::PRUNE_RUNNING)).to_string())
    }
}
