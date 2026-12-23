use super::Database;
use std::fs::{File, TryLockError};
use std::io::{ErrorKind, Result};

impl Database {
    pub(super) fn prune_held(&self) -> Result<bool> {
        let file = match File::open(self.0.path.with_extension("prune-lock")) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
        };
        match file.try_lock_shared() {
            Ok(()) => Ok(false),
            Err(TryLockError::WouldBlock) => Ok(true),
            Err(TryLockError::Error(e)) => Err(e),
        }
    }
}
