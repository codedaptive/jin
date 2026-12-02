//! `stop_traced`: stop every process of a traced run, SIGTERM first, then SIGKILL after the grace.
//!
//! No sibling unit tests: it signals and waits on live tracees, which a unit test may not. It is proved by
//! `tests/trace_linux.rs` on Linux.
//!
//! `unsafe`: `kill` on this thread's tracees, which are not reaped while they are in its map.

use std::thread;
use std::time::{Duration, Instant};

use crate::trace::linux::step::Step;
use crate::trace::linux::sys::{kill, SIGKILL, SIGTERM, WNOHANG};
use crate::trace::linux::tracer::Tracer;
use crate::trace::linux::watch_traced::IDLE;

/// Sends SIGTERM to every tracee, then keeps the tracer stepping for up to `grace`, so each tracee is resumed with
/// the SIGTERM it stops with (a tracee acts on a signal only when its tracer passes it on) and its end is reaped.
/// Every tracee still left then gets SIGKILL, which needs no passing on, and the tracer waits until none is left.
/// The last wait also ends when this thread has no child or tracee left at all, so a stale id left in the map, one
/// whose end was never reported, cannot keep it waiting.
pub(crate) fn stop_traced(tracer: &mut Tracer, grace: Duration) {
    signal_each(tracer, SIGTERM);
    let start = Instant::now();
    while !tracer.tracees.is_empty() && start.elapsed() < grace {
        match tracer.step(WNOHANG) {
            Step::Event => {}
            Step::Idle => thread::sleep(IDLE),
            Step::NoTracees => return,
        }
    }
    signal_each(tracer, SIGKILL);
    while !tracer.tracees.is_empty() {
        if tracer.step(0) == Step::NoTracees {
            return;
        }
    }
}

/// Sends `signal` to every tracee in `tracer`'s map.
fn signal_each(tracer: &Tracer, signal: i32) {
    for &pid in tracer.tracees.keys() {
        // SAFETY: a plain signal; the pid is a tracee not yet reaped, so it is still this run's.
        unsafe { kill(pid, signal) };
    }
}
