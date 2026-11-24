use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lookup::Narrowing;
use crate::store::Store;

use super::{run_exclusive_narrowed, RunAnswer, RunError, RunOutput};

/// Runs `run` for `check_id` and `key` while holding the folder's run lock (spec s11, one run at a time in a
/// folder). A caller that had to wait is answered by a receipt for this check and key that the holder published
/// meanwhile, if it is a whole run's and not `not available`, and does not run; with no such receipt (the
/// holder's run failed, was a `--failed` run, or was not available) it runs itself. The run is marked started
/// before `run` is called and the mark cleared once it is published, so a run killed midway shows as unfinished;
/// a failed `run` clears its mark and publishes nothing. `on_wait` is called once per `interval` while waiting.
/// The lock is let go on return.
/// It is `run_exclusive_narrowed` under the default narrowing, which admits every receipt.
pub fn run_exclusive<F: FnOnce() -> Result<RunOutput, String>>(
    store: &mut Store,
    check_id: &str,
    key: &ReceiptKey,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
    run: F,
) -> Result<RunAnswer, RunError> {
    run_exclusive_narrowed(store, check_id, key, &Narrowing::default(), interval, on_wait, run)
}
