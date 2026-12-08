use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lookup::Narrowing;
use crate::store::Store;

use super::run_locked_staged::run_locked_staged;
use super::{RunAnswer, RunError, StagedRunOutput};

/// Runs `run` for `check_id` and `key` while holding the folder's lock and then the check's lock (`run_locked_staged`
/// with `parallel` false), as `run_exclusive_narrowed` does (spec s11; a caller that had to wait is answered by a
/// receipt published meanwhile that `narrowing` admits, else runs itself; the run is marked started before `run` and
/// the mark cleared once it is published; `on_wait` is called once per `interval` while waiting; the locks are let go
/// on return), except that `run` is given the store, so it can stage its log under the locks
/// (`Store::stage_log_path`) and seal its receipt from `staged.log`. The output is kept with `Store::publish_staged`,
/// which moves the staged copy into `logs/<id>.log`; a staged log that is not the receipt's `log` part is refused as
/// `PublishError::LogChanged` and nothing is kept. A failed `run` clears its mark and publishes nothing; a staged copy
/// it made and dropped stays in `tmp/` until the first `open_store` after this process ends.
pub fn run_exclusive_staged<F: FnOnce(&Store) -> Result<StagedRunOutput, String>>(
    store: &mut Store,
    check_id: &str,
    key: &ReceiptKey,
    narrowing: &Narrowing,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
    run: F,
) -> Result<RunAnswer, RunError> {
    run_locked_staged(store, check_id, key, narrowing, false, interval, on_wait, run)
}
