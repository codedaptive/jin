use std::thread;
use std::time::{Duration, Instant};

use super::{marks, World};

/// How often the marks file is read again.
const POLL: Duration = Duration::from_millis(50);

/// Waits until at least `count` lines of the marks file equal `line`: true when they do, false once `limit` passed
/// without it. The sync point for a case that acts while a check command runs.
pub fn wait_for_mark(w: &World, line: &str, count: usize, limit: Duration) -> bool {
    let started = Instant::now();
    loop {
        if marks(w).lines().filter(|l| *l == line).count() >= count {
            return true;
        }
        if started.elapsed() >= limit {
            return false;
        }
        thread::sleep(POLL);
    }
}
