use std::fs::TryLockError;

pub(super) fn lock_retrying(
    mut try_lock: impl FnMut() -> Result<(), TryLockError>,
    mut pause: impl FnMut(),
) -> Result<bool, std::io::Error> {
    const LOCK_TRIES: usize = 10;
    for attempt in 1..=LOCK_TRIES {
        if attempt > 1 {
            pause();
        }
        match try_lock() {
            Ok(()) => return Ok(true),
            Err(TryLockError::Error(e)) => return Err(e),
            Err(TryLockError::WouldBlock) => continue,
        }
    }
    Ok(false)
}
