use std::path::Path;
use std::time::Duration;

use super::{acquire_run_lock, LockFailure, RunLocks};

pub(crate) fn take_run_locks(
    lock: &Path,
    check_lock: &Path,
    parallel: bool,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
) -> Result<RunLocks, LockFailure> {
    let base = lock.parent().unwrap_or(Path::new("."));
    let tmp = base.join(crate::store::TMP_DIR);
    let mut take = |path: &Path| {
        let relative = path.strip_prefix(base).map_err(std::io::Error::other)?;
        let queue = base.join(crate::store::QUEUE).join(relative);
        let holder = base.join(crate::store::HOLDERS).join(relative);
        let lock_name = base.file_name().into_iter().chain(relative.iter())
            .map(|part| part.to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        acquire_run_lock(path, &lock_name, &tmp, &queue, &holder, interval, on_wait)
    };
    let (folder, folder_since) = if parallel {
        (None, None)
    } else {
        let (held, since) = take(lock).map_err(LockFailure::Folder)?;
        (Some(held), since)
    };
    let (check, check_since) = take(check_lock).map_err(LockFailure::Check)?;
    let waited = check.held.waited || folder.as_ref().is_some_and(|lock| lock.held.waited);
    Ok(RunLocks { _check: check, _folder: folder, waited, held_since_ms: folder_since.or(check_since) })
}
