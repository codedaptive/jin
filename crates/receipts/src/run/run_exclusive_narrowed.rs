use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lookup::Narrowing;
use crate::store::Store;

use super::run_under_lock::run_under_lock;
use super::{RunAnswer, RunError, RunOutput};

/// Runs `run` for `check_id` and `key` while holding the folder's run lock and then the check's lock
/// (`Store::check_lock_path`), so it never overlaps a parallel run of itself (spec s11, one run at a time in a
/// folder). A caller that had to wait is answered by the newest receipt for this check and key published meanwhile,
/// if it is a whole run's and not `not available`, and `narrowing` admits it (`narrowed_candidates`: its `build`, a
/// valid build signature and, under `narrowing.here`, this platform with these tool versions, spec s8), and does not
/// run; with no such receipt (the holder's run failed, was a `--failed` run, was not available, was made on another
/// platform or with other tool versions under `here`, or a newer receipt the narrowing refuses shadows it) it runs
/// itself. The run is marked started before `run` is called and the mark cleared once it is published
/// (`Store::publish`, with the output's log bytes), so a run killed midway shows as unfinished; a failed `run` clears
/// its mark and publishes nothing. `on_wait` is called once per `interval` while waiting. The locks are let go on
/// return. `run_locked_staged` shares this body; there `run` is given the store and its output carries a staged
/// log in place of the log bytes.
pub fn run_exclusive_narrowed<F: FnOnce() -> Result<RunOutput, String>>(
    store: &mut Store,
    check_id: &str,
    key: &ReceiptKey,
    narrowing: &Narrowing,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
    run: F,
) -> Result<RunAnswer, RunError> {
    run_under_lock(store, check_id, key, narrowing, false, interval, on_wait, |_| run(), |store, output: RunOutput| {
        let published =
            store.publish(&output.sealed, &output.test_names, output.scope, &output.log, &output.results)?;
        Ok((output.sealed.receipt, published))
    })
}
