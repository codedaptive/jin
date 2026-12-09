use std::path::Path;
use std::time::Duration;

use super::{acquire_lock, LockFailure, RunLocks};

/// Takes the run locks (spec s11), in this order: the folder's run lock at `lock` first unless `parallel`, then always
/// the check's lock at `check_lock`. `interval` and `on_wait` are as for `acquire_lock`, for each lock. The answer's
/// `waited` is true when another caller held either lock first; reading the store's index again is the caller's
/// choice. A lock that cannot be taken answers which one (`LockFailure`); a folder lock already taken is then let go.
pub(crate) fn take_run_locks(
    lock: &Path,
    check_lock: &Path,
    parallel: bool,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
) -> Result<RunLocks, LockFailure> {
    let folder = if parallel {
        None
    } else {
        Some(acquire_lock(lock, interval, on_wait).map_err(LockFailure::Folder)?)
    };
    let check = acquire_lock(check_lock, interval, on_wait).map_err(LockFailure::Check)?;
    let waited = check.waited || folder.as_ref().is_some_and(|held| held.waited);
    Ok(RunLocks { _check: check, _folder: folder, waited })
}
