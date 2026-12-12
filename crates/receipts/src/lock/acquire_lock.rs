use std::fs::OpenOptions;
use std::io;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use super::{try_lock, wait_pause, LockHeld, RunLock};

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
        thread::sleep(wait_pause(interval));
    }
    Ok(LockHeld { lock: RunLock { _file: file }, waited })
}
