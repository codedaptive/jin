use std::io;
use std::path::Path;
use std::time::Duration;

use crate::lock::{acquire_lock, LockHeld};

use super::layout::INDEX_LOCK_FILE;

/// How often a waiter looks again. A holder only changes `validation/jin/`, each file written in `.jin/tmp/` and
/// renamed into place, and saves the index, so a short pause keeps the wait close to the holder's work; no report is
/// made, so this is only the polling pace.
const INDEX_LOCK_INTERVAL: Duration = Duration::from_millis(5);

pub(in crate::store) fn hold_index_lock(base: &Path) -> io::Result<LockHeld> {
    acquire_lock(&base.join(INDEX_LOCK_FILE), INDEX_LOCK_INTERVAL, &mut |_| {})
}
