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
/// waits for a parallel run of another check.
///
/// A caller that had to wait is answered by the newest receipt for this check and key published meanwhile, if it is
/// a whole run's and not `not available`, and `narrowing` admits it (`narrowed_candidates`: its `build`, a valid
/// build signature and, under `narrowing.here`, this platform with these tool versions, spec s8), and does not run;
/// with no such receipt (the holder's run failed, was a `--failed` run, was not available, was made on another
/// platform or with other tool versions under `here`, or a newer receipt the narrowing refuses shadows it) it runs
/// itself. The run is marked started before `run` is called and the mark cleared once it is published, so a run
/// killed midway shows as unfinished. `run` is given the store, so it can stage its log under the locks
/// (`Store::stage_log_path`) and seal its receipt from `staged.log`. The output is kept with `Store::publish_staged`,
/// which moves the staged copy into `logs/<id>.log`; a staged log that is not the receipt's `log` part is refused as
/// `PublishError::LogChanged` and nothing is kept. A failed `run` clears its mark and publishes nothing; a staged copy
/// it made and dropped stays in `tmp/` until the first `open_store` after this process ends. `on_wait` is called once
/// per `interval` while waiting; the locks are let go on return.
// the store, the check and its key, the narrowing, the `parallel` flag that picks the locks, the wait's interval and
// callback, and the run: each a separate input the caller sets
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
