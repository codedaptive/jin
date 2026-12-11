use std::fs;
use std::time::Duration;

use crate::lock::{take_run_locks, LockFailure};
use crate::run::StagedRunOutput;

use super::{PublishError, PublishLockedError, Published, ReceiptsMode, Store};

impl Store {
    pub fn publish_staged_locked(
        &mut self,
        check_id: &str,
        parallel: bool,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
        output: StagedRunOutput,
    ) -> Result<Published, PublishLockedError> {
        if self.mode == ReceiptsMode::NotSettled {
            let _ = fs::remove_file(&output.staged.path);
            return Err(PublishLockedError::Publish(PublishError::NotSettled));
        }
        let _locks = take_run_locks(&self.lock_path(), &self.check_lock_path(check_id), parallel, interval, on_wait)
            .map_err(|failure| match failure {
                LockFailure::Folder(error) => PublishLockedError::Folder(error),
                LockFailure::Check(error) => PublishLockedError::Check(error),
            })?;
        self.refresh();
        self.publish_staged(&output.sealed, &output.test_names, output.scope, output.staged, &output.results)
            .map_err(PublishLockedError::Publish)
    }
}
