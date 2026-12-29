use super::lock_retrying::lock_retrying;
use crate::Database;
use cjin_store::Unusable;
use std::fs::File;
use std::time::Duration;

impl Database {
    pub(crate) fn prune_lock(&self) -> Result<File, String> {
        let file = File::options().create(true).write(true).truncate(false)
            .open(self.0.path.with_extension("prune-lock"))
            .map_err(|e| self.failure("prune_all", e))?;
        match lock_retrying(|| file.try_lock(), || std::thread::sleep(Duration::from_millis(1))) {
            Ok(true) => Ok(file),
            Ok(false) => Err(self.3.mark(Unusable::new(Unusable::PRUNE_RUNNING)).to_string()),
            Err(e) => Err(self.failure("prune_all", e)),
        }
    }
}
