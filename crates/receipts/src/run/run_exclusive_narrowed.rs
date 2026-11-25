use std::collections::BTreeSet;
use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lock::acquire_lock;
use crate::lookup::{counts_for_key, narrowed_candidates, Narrowing};
use crate::platform::made_here;
use crate::receipt::Receipt;
use crate::store::Store;

use super::{RunAnswer, RunError, RunOutput};

/// Runs `run` for `check_id` and `key` while holding the folder's run lock (spec s11, one run at a time in a
/// folder). A caller that had to wait is answered by the newest receipt for this check and key published meanwhile,
/// if it is a whole run's and not `not available`, `narrowing`'s `build` and a valid build signature
/// admit it (`narrowed_candidates`) and, under `narrowing.here`, it was made on this platform with these tool versions
/// (`made_here`, spec s6 `--here`), and does not run; with no such receipt (the holder's run failed, was a `--failed`
/// run, was not available, was made elsewhere under `--here`, or a newer receipt the narrowing refuses shadows it) it
/// runs itself. The run is marked started before `run` is called and the mark cleared once it is published, so a run
/// killed midway shows as unfinished; a failed `run` clears its mark and publishes nothing. `on_wait` is called once
/// per `interval` while waiting. The lock is let go on return.
pub fn run_exclusive_narrowed<F: FnOnce() -> Result<RunOutput, String>>(
    store: &mut Store,
    check_id: &str,
    key: &ReceiptKey,
    narrowing: &Narrowing,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
    run: F,
) -> Result<RunAnswer, RunError> {
    let before: BTreeSet<String> =
        matching(store, check_id, key, narrowing).into_iter().map(|receipt| receipt.id).collect();
    let held = acquire_lock(&store.lock_path(), interval, on_wait)?;
    if held.waited {
        store.refresh()?;
        // Several new receipts can only come from several holders in turn; the latest started is the answer.
        let first = matching(store, check_id, key, narrowing)
            .into_iter()
            .filter(|receipt| !before.contains(&receipt.id))
            .max_by(|a, b| (a.time.started_ms, &a.id).cmp(&(b.time.started_ms, &b.id)));
        if let Some(receipt) = first {
            return Ok(RunAnswer::AnsweredByFirst(receipt));
        }
    }
    let mark = store.mark_start(check_id, key)?;
    let output = match run() {
        Ok(output) => output,
        Err(error) => {
            store.clear_mark(&mark)?;
            return Err(RunError::Run(error));
        }
    };
    let published = store.publish(&output.sealed, &output.test_names, output.scope, &output.log, &output.results)?;
    store.clear_mark(&mark)?;
    store.clear_dead_marks(check_id, key)?;
    Ok(RunAnswer::Ran { receipt: output.sealed.receipt, published })
}

/// This check's receipts the store knows of that `narrowing` admits and no later refused attempt shadows
/// (`narrowed_candidates`), that were made here when `narrowing.here` is set (`made_here`, spec s6), and that can
/// answer `key`: a whole run's, never a `--failed` run's or a `not available` one (spec s7, s8).
fn matching(store: &Store, check_id: &str, key: &ReceiptKey, narrowing: &Narrowing) -> Vec<Receipt> {
    narrowed_candidates(&store.receipts(check_id), narrowing)
        .into_iter()
        .filter(|stored| counts_for_key(stored, key))
        .filter(|stored| narrowing.here.as_ref().is_none_or(|here| made_here(&stored.receipt, here)))
        .map(|stored| stored.receipt)
        .collect()
}
