use std::collections::BTreeSet;
use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lock::acquire_lock;
use crate::lookup::{counts_for_key, narrowed_candidates, Narrowing};
use crate::receipt::Receipt;
use crate::store::{PublishError, Published, Store};

use super::{RunAnswer, RunError};

/// The body `run_exclusive_narrowed` and `run_locked_staged` share: takes the folder's run lock unless `parallel`,
/// then always the check's lock (`Store::check_lock_path`), in that order, holding both to the end; answers a caller
/// that had to wait for either from a receipt published meanwhile, else marks the run started, calls `run` with the
/// store, and keeps its output with `publish`. `run` borrows the store only while it runs, so `publish` can change it.
/// The public forms' docs say what each step means.
#[allow(clippy::too_many_arguments)] // the public forms' seven inputs plus the two steps that differ between them
pub(super) fn run_under_lock<O, R, P>(
    store: &mut Store,
    check_id: &str,
    key: &ReceiptKey,
    narrowing: &Narrowing,
    parallel: bool,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
    run: R,
    publish: P,
) -> Result<RunAnswer, RunError>
where
    R: FnOnce(&Store) -> Result<O, String>,
    P: FnOnce(&mut Store, O) -> Result<(Receipt, Published), PublishError>,
{
    let before: BTreeSet<String> =
        matching(store, check_id, key, narrowing).into_iter().map(|receipt| receipt.id).collect();
    let folder = if parallel { None } else { Some(acquire_lock(&store.lock_path(), interval, on_wait)?) };
    let check = acquire_lock(&store.check_lock_path(check_id), interval, on_wait)?;
    if check.waited || folder.as_ref().is_some_and(|held| held.waited) {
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
    let output = match run(&*store) {
        Ok(output) => output,
        Err(error) => {
            store.clear_mark(&mark)?;
            return Err(RunError::Run(error));
        }
    };
    let (receipt, published) = publish(store, output)?;
    store.clear_mark(&mark)?;
    store.clear_dead_marks(check_id, key)?;
    Ok(RunAnswer::Ran { receipt, published })
}

/// This check's receipts the store knows of that `narrowing` admits and no later refused attempt shadows
/// (`narrowed_candidates`, which applies `narrowing.here` too), and that can answer `key`: a whole run's, never a
/// `--failed` run's or a `not available` one (spec s7, s8).
fn matching(store: &Store, check_id: &str, key: &ReceiptKey, narrowing: &Narrowing) -> Vec<Receipt> {
    narrowed_candidates(&store.receipts(check_id), narrowing)
        .into_iter()
        .filter(|stored| counts_for_key(stored, key))
        .map(|stored| stored.receipt)
        .collect()
}
