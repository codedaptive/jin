use std::collections::BTreeSet;
use std::io;
use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lock::take_run_locks;
use crate::lookup::{counts_for_key, narrowed_candidates, Narrowing};
use crate::receipt::Receipt;
use crate::store::{PublishError, Published, Store};

use super::{RunAnswer, RunError};

#[allow(clippy::too_many_arguments)]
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
    let locks = take_run_locks(&store.lock_path(), &store.check_lock_path(check_id), parallel, interval, on_wait)
        .map_err(io::Error::from)?;
    if locks.waited {
        store.refresh();
        let first = matching(store, check_id, key, narrowing)
            .into_iter()
            .filter(|receipt| {
                !before.contains(&receipt.id) || locks.held_since_ms.is_some_and(|t| receipt.time.started_ms >= t)
            })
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
    let published = publish(store, output);
    let cleared = store.clear_mark(&mark);
    let (receipt, published) = published?;
    cleared?;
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
