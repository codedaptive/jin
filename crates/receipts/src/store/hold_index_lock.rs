use std::io;
use std::path::Path;
use std::time::Duration;

use crate::lock::{acquire_lock, LockHeld};

use super::layout::INDEX_LOCK_FILE;

/// How often a waiter looks again. The lock is held only for one write and one index save, so a short pause keeps
/// the wait close to the holder's work; no report is made, so this is only the polling pace.
const INDEX_LOCK_INTERVAL: Duration = Duration::from_millis(5);

/// Takes the innermost lock, `<base>/index.lock`, held only around one receipt set's write to `validation/jin/` and
/// the index's build and save, so two writers never lose an index entry. It is held briefly, so its wait is not
/// reported. The caller may hold the folder's and the check's locks, never the other way round.
pub(super) fn hold_index_lock(base: &Path) -> io::Result<LockHeld> {
    acquire_lock(&base.join(INDEX_LOCK_FILE), INDEX_LOCK_INTERVAL, &mut |_| {})
}
