use std::time::Duration;

use crate::lock::{take_run_locks, LockFailure};
use crate::run::StagedRunOutput;

use super::{PublishLockedError, Published, Store};

impl Store {
    /// Publishes `output` (`publish_staged`, with `output.scope`) under the run locks the check's `parallel` flag asks
    /// for (spec s11): the folder's lock (`lock_path`) first unless `parallel`, then always the check's lock
    /// (`check_lock_path`). It is for a run made outside the folder, whose publish alone takes the locks. `on_wait`
    /// is called once per `interval` while it waits for a lock. Once it holds them it always reads the store's index
    /// again, since another run may have published while it waited, then publishes. The locks are let go on return.
    ///
    /// A lock that cannot be taken answers `Folder` or `Check`, and `publish_staged`'s refusal or failure `Publish`.
    /// The index read again never fails (`Store::refresh`: an unreadable index is built again and a save that fails is
    /// skipped), so it never answers `Refresh`. A lock failure never calls `publish_staged`: the staged copy is
    /// dropped unpublished and stays in `tmp/` until the first `open_store` after this process ends.
    pub fn publish_staged_locked(
        &mut self,
        check_id: &str,
        parallel: bool,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
        output: StagedRunOutput,
    ) -> Result<Published, PublishLockedError> {
        let _locks = take_run_locks(&self.lock_path(), &self.check_lock_path(check_id), parallel, interval, on_wait)
            .map_err(|failure| match failure {
                LockFailure::Folder(error) => PublishLockedError::Folder(error),
                LockFailure::Check(error) => PublishLockedError::Check(error),
            })?;
        self.refresh().map_err(PublishLockedError::Refresh)?;
        self.publish_staged(&output.sealed, &output.test_names, output.scope, output.staged, &output.results)
            .map_err(PublishLockedError::Publish)
    }
}
