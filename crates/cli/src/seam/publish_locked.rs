//! publish_locked: a reproduce's receipt kept under the folder's run lock (spec s11, s14), as a whole run's is.
//! No sibling unit test: it takes a real lock and writes a real store. The ZIT
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims covers it.
use receipts::{acquire_lock, Published, RunOutput, Store};

use super::run_locked::WAIT_LINE_EVERY;
use super::say_waiting::say_waiting;
use super::SeamError;

/// Publishes `output` into `store` (`Store::publish`) under the folder's run lock, saying on stderr at each
/// `WAIT_LINE_EVERY` that it waits while another run holds it, after reading the store's index again, since another
/// run may have published while it waited. The run itself happened in a clean checkout outside the folder, so only
/// the publish takes the folder's lock (spec s11). Its caller publishes only a receipt that answers for the folder's
/// code now, since `output.scope` is the whole run's and so the receipt goes into validation/tensile/ too, replacing
/// the check's receipt there for the platform. A lock, index or publish that fails broke the run.
pub(super) fn publish_locked(store: &mut Store, output: &RunOutput) -> Result<Published, SeamError> {
    let _held = acquire_lock(&store.lock_path(), WAIT_LINE_EVERY, &mut say_waiting)
        .map_err(|error| SeamError::Broke(format!("the folder's run lock cannot be taken: {error}")))?;
    store.refresh().map_err(|error| SeamError::Broke(format!("the store .tensile/ cannot be read: {error}")))?;
    store
        .publish(&output.sealed, &output.test_names, output.scope, &output.log, &output.results)
        .map_err(|error| SeamError::Broke(format!("the receipt cannot be kept: {error}")))
}
