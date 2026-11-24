//! The bounded wait of a git call: how long a child may take before it is given up on.

use super::read_child_activity;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

/// How often a running child is checked for exit. Short against the usual few milliseconds of `rev-parse`.
const POLL: Duration = Duration::from_millis(2);

/// The exit status of `child`, or None when it is given up on (it is then killed and reaped): when it has
/// been stuck for `stall`, or has run for `cap` in all.
///
/// Stuck means waiting on something: read as not ready to run, and no CPU used since the last look. A child
/// the machine is too busy to schedule (every process of a reniced test run starved by a full load) is ready
/// to run, and a live child the kernel will not describe is not known to wait, so both are waited for until
/// `cap`. A git killed for the machine being busy gives no answer, which its callers read as "not in git", so
/// a session would answer a path inside its repository as outside. Where the platform has no reading, every
/// child reads as stuck, so there `stall` bounds wall time.
pub(crate) fn wait_bounded(child: &mut Child, stall: Duration, cap: Duration) -> Option<ExitStatus> {
    let started = Instant::now();
    let mut working_at = started;
    let mut cpu = None;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) => {
                let now = Instant::now();
                match read_child_activity(child.id()) {
                    Some(seen) => {
                        if seen.runnable || cpu.is_some_and(|before| seen.cpu > before) {
                            working_at = now;
                        }
                        cpu = Some(seen.cpu);
                    }
                    None => working_at = now,
                }
                if now.duration_since(working_at) < stall && now.duration_since(started) < cap {
                    std::thread::sleep(POLL);
                    continue;
                }
            }
            Err(_) => {}
        }
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
}
