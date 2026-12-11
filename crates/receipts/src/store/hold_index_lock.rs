use std::io;
use std::path::Path;
use std::time::Duration;

use crate::lock::{acquire_lock, LockHeld};

use super::layout::INDEX_LOCK_FILE;

/// How often a waiter looks again. A holder only changes `validation/jin/`, each file written in `.jin/tmp/` and
/// renamed into place, and saves the index, so a short pause keeps the wait close to the holder's work; no report is
/// made, so this is only the polling pace.
const INDEX_LOCK_INTERVAL: Duration = Duration::from_millis(5);

/// Takes the innermost lock, `<base>/index.lock`, held around a writer's change to `validation/jin/` (each file written
/// in `.jin/tmp/`, then renamed into place) with the index update and save after it, and around a load's save of a
/// changed index (a load builds the index before taking it), so two writers never lose an index entry. A publish or
/// write-back that cannot take it still writes and skips the index save. It is held briefly, so its wait is not
/// reported. The caller may hold the folder's and the check's locks, never the other way round.
pub(super) fn hold_index_lock(base: &Path) -> io::Result<LockHeld> {
    acquire_lock(&base.join(INDEX_LOCK_FILE), INDEX_LOCK_INTERVAL, &mut |_| {})
}
