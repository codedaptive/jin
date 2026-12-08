use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lookup::Narrowing;
use crate::store::Store;

use super::run_under_lock::run_under_lock;
use super::{RunAnswer, RunError, StagedRunOutput};

/// Runs `run` for `check_id` and `key` under the locks the check's `parallel` flag asks for (spec s4 `parallel`,
/// s11). A parallel check takes only its own lock (`Store::check_lock_path`), so it never waits for another check,
/// and a second run of it waits and is answered by the first's receipt when the key matches. A non-parallel check
/// takes the folder's lock (`Store::lock_path`) and then its own, so non-parallel checks run one at a time and none
/// waits for a parallel run of another check. Otherwise as `run_exclusive_staged`: a caller that had to wait is
/// answered by a receipt published meanwhile that `narrowing` admits, else runs itself; `run` is given the store, so
/// it can stage its log under the locks, and the output is kept with `Store::publish_staged`; `on_wait` is called
/// once per `interval` while waiting; the locks are let go on return.
// run_exclusive_staged's seven inputs plus the `parallel` flag that picks the locks
#[allow(clippy::too_many_arguments)]
pub fn run_locked_staged<F: FnOnce(&Store) -> Result<StagedRunOutput, String>>(
    store: &mut Store,
    check_id: &str,
    key: &ReceiptKey,
    narrowing: &Narrowing,
    parallel: bool,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
    run: F,
) -> Result<RunAnswer, RunError> {
    run_under_lock(store, check_id, key, narrowing, parallel, interval, on_wait, run, |store, output: StagedRunOutput| {
        let published =
            store.publish_staged(&output.sealed, &output.test_names, output.scope, output.staged, &output.results)?;
        Ok((output.sealed.receipt, published))
    })
}
