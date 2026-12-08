use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use super::{LockHeld, RunLock};

/// The pause between tries is the report interval, kept between these bounds: never a busy loop, and never so long
/// that the lock stays free for a noticeable time after the first run lets it go.
const SHORTEST_PAUSE: Duration = Duration::from_millis(1);
const LONGEST_PAUSE: Duration = Duration::from_millis(50);

/// Takes the lock at `path` (the file made if missing; its folder must exist), waiting while another caller holds
/// it. While waiting it calls `on_wait` with the time waited so far once per `interval`, so a caller can say it is
/// waiting and nothing above it takes the wait for a hang.
///
/// The lock is the standard library's exclusive file lock, `flock(LOCK_EX | LOCK_NB)` on Unix: it belongs to the
/// open file, so two opens in one process conflict as two processes do, and the system drops it when the process
/// dies.
pub fn acquire_lock(path: &Path, interval: Duration, on_wait: &mut dyn FnMut(Duration)) -> io::Result<LockHeld> {
    let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)?;
    let start = Instant::now();
    let mut next_report = interval;
    let mut waited = false;
    while !try_lock(&file)? {
        waited = true;
        let elapsed = start.elapsed();
        if elapsed >= next_report {
            on_wait(elapsed);
            next_report = elapsed + interval;
        }
        thread::sleep(interval.clamp(SHORTEST_PAUSE, LONGEST_PAUSE));
    }
    Ok(LockHeld { lock: RunLock { _file: file }, waited })
}

/// One try for the lock without waiting: true when taken, false while another holds it.
fn try_lock(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
