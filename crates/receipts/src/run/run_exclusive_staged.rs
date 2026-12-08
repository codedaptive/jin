use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lookup::Narrowing;
use crate::store::Store;

use super::run_under_lock::run_under_lock;
use super::{RunAnswer, RunError, StagedRunOutput};

/// Runs `run` for `check_id` and `key` while holding the folder's run lock, as `run_exclusive_narrowed` does (spec
/// s11; a caller that had to wait is answered by a receipt published meanwhile that `narrowing` admits, else runs
/// itself; the run is marked started before `run` and the mark cleared once it is published; `on_wait` is called once
/// per `interval` while waiting; the lock is let go on return), except that `run` is given the store, so it can
/// stage its log under the lock (`Store::stage_log_path`) and seal its receipt from `staged.log`. The output is kept
/// with `Store::publish_staged`, which moves the staged copy into `logs/<id>.log`; a staged log that is not the
/// receipt's `log` part is refused as `PublishError::LogChanged` and nothing is kept. A failed `run` clears its mark
/// and publishes nothing; a staged copy it made and dropped stays in `tmp/` until the first `open_store` after this
/// process ends.
pub fn run_exclusive_staged<F: FnOnce(&Store) -> Result<StagedRunOutput, String>>(
    store: &mut Store,
    check_id: &str,
    key: &ReceiptKey,
    narrowing: &Narrowing,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
    run: F,
) -> Result<RunAnswer, RunError> {
    run_under_lock(store, check_id, key, narrowing, interval, on_wait, run, |store, output: StagedRunOutput| {
        let published =
            store.publish_staged(&output.sealed, &output.test_names, output.scope, output.staged, &output.results)?;
        Ok((output.sealed.receipt, published))
    })
}
