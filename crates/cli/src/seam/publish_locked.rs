//! publish_locked: a reproduce's receipt kept under the run locks its check's `parallel` flag asks for (spec s11,
//! s14), with its own scope.
//! No sibling unit test: it takes a real lock and writes a real store. The ZIT
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims covers it.
use checks::Check;
use receipts::{acquire_lock, Published, StagedRunOutput, Store};

use super::run_locked::WAIT_LINE_EVERY;
use super::say_waiting::say_waiting;
use super::SeamError;

/// Publishes `output` into `store` (`Store::publish_staged`, which moves its staged log into the store) under the
/// run locks `check` asks for: the folder's lock first unless the check is parallel, then always the check's own
/// (`Store::check_lock_path`). It says on stderr at each `WAIT_LINE_EVERY` that it waits while another run holds a
/// lock, and reads the store's index again once it holds them, since another run may have published while it waited.
/// The run itself happened in a clean checkout outside the folder, so only the publish takes the locks (spec s11). It
/// publishes with `output.scope`: a whole run's receipt goes into validation/jin/ too, replacing the check's receipt
/// there for the platform; a `RunScope::Reproduce` one stays in the store (spec s14). A lock, index or publish that
/// fails broke the run, a staged log that is not the receipt's log part (`PublishError::LogChanged`, naming the log)
/// included.
pub(super) fn publish_locked(store: &mut Store, output: StagedRunOutput, check: &Check) -> Result<Published, SeamError> {
    let _folder = if check.parallel {
        None
    } else {
        Some(
            acquire_lock(&store.lock_path(), WAIT_LINE_EVERY, &mut say_waiting)
                .map_err(|error| SeamError::Broke(format!("the folder's run lock cannot be taken: {error}")))?,
        )
    };
    let _check = acquire_lock(&store.check_lock_path(&check.id), WAIT_LINE_EVERY, &mut say_waiting)
        .map_err(|error| SeamError::Broke(format!("the check's run lock cannot be taken: {error}")))?;
    store.refresh().map_err(|error| SeamError::Broke(format!("the store .jin/ cannot be read: {error}")))?;
    store
        .publish_staged(&output.sealed, &output.test_names, output.scope, output.staged, &output.results)
        .map_err(|error| SeamError::Broke(format!("the receipt cannot be kept: {error}")))
}
