//! publish_locked: a reproduce's receipt kept under the run locks its check's `parallel` flag asks for (spec s11,
//! s14), with its own scope.
//! No sibling unit test: it takes a real lock and writes a real store. The ZIT
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims covers it.
use checks::Check;
use receipts::{PublishLockedError, Published, StagedRunOutput, Store};

use super::run_locked::WAIT_LINE_EVERY;
use super::say_waiting::say_waiting;
use super::SeamError;

/// Publishes `output` into `store` under `check`'s run locks through `Store::publish_staged_locked`, which says on
/// stderr through `say_waiting` each `WAIT_LINE_EVERY` it waits, takes the folder's lock unless the check is parallel
/// and then the check's own, and reads the store's index again once it holds them. It publishes with `output.scope`:
/// a whole run's receipt goes into validation/jin/ too unless its verdict is `not available`, a `RunScope::Reproduce`
/// one stays in the store (spec s14).
/// Each failure broke the run, with its own text.
pub(super) fn publish_locked(
    store: &mut Store,
    output: StagedRunOutput,
    check: &Check,
) -> Result<Published, SeamError> {
    store.publish_staged_locked(&check.id, check.parallel, WAIT_LINE_EVERY, &mut say_waiting, output).map_err(|error| {
        SeamError::Broke(match error {
            PublishLockedError::Folder(e) => format!("the folder's run lock cannot be taken: {e}"),
            PublishLockedError::Check(e) => format!("the check's run lock cannot be taken: {e}"),
            PublishLockedError::Publish(e) => format!("the receipt cannot be kept: {e}"),
            // Not taken: receipts never returns PublishLockedError::Refresh; this arm matches it while it exists.
            #[allow(unreachable_patterns)]
            other => format!("the store .jin/ cannot be read: {other:?}"),
        })
    })
}
