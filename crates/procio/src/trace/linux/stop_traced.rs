//! `stop_traced`: stop every process of a traced run, SIGTERM first, then SIGKILL each round after the grace, with
//! the alive line going on and a line naming what the stop still waits on.
//!
//! No sibling unit tests: it signals and waits on live tracees, which a unit test may not. Its line
//! (`kill_wait_line`) has its own; it is proved by `tests/trace_linux.rs` on Linux.
//!
//! `unsafe`: `kill` on this thread's tracees, which are not reaped while they are in its map.

use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

use crate::trace::linux::kill_wait_line::kill_wait_line;
use crate::trace::linux::step::Step;
use crate::trace::linux::sys::{kill, SIGKILL, SIGTERM, WNOHANG};
use crate::trace::linux::tracer::Tracer;
use crate::trace::linux::watch_traced::IDLE;

/// Sends SIGTERM to every tracee, then keeps the tracer stepping for up to `grace`, so each tracee is resumed with
/// the SIGTERM it stops with (a tracee acts on a signal only when its tracer passes it on) and its end is reaped.
/// After the grace, each round sends SIGKILL, which needs no passing on, to every tracee then in the map, so one
/// attached since the last round (a fork or clone child reported while stepping) gets it too, then steps once
/// without blocking. `alive` is called every round, grace included: it prints the run's alive line when one is due
/// and returns whether it did; after the kill, each time it did, a line on stderr names the tracees still waited on.
/// There is no time ceiling: a tracee SIGKILL cannot end keeps it waiting, as Jin stops what it started (spec s11).
/// The wait ends when the map is empty, or when this thread has no child or tracee left at all, so a stale id left
/// in the map, one whose end was never reported, cannot keep it waiting.
pub(crate) fn stop_traced(tracer: &mut Tracer, grace: Duration, mut alive: impl FnMut() -> bool) {
    signal_each(tracer, SIGTERM);
    let start = Instant::now();
    while !tracer.tracees.is_empty() && start.elapsed() < grace {
        alive();
        if !step_once(tracer) {
            return;
        }
    }
    loop {
        signal_each(tracer, SIGKILL);
        if tracer.tracees.is_empty() {
            return;
        }
        if alive() {
            let ids: Vec<i32> = tracer.tracees.keys().copied().collect();
            // Not `eprintln!`: it panics when stderr is closed, which would leave the tree unstopped.
            let _ = writeln!(io::stderr(), "{}", kill_wait_line(&ids));
        }
        if !step_once(tracer) {
            return;
        }
    }
}

/// Steps the tracer once without blocking, sleeping `IDLE` when nothing changed; false when no tracee is left.
fn step_once(tracer: &mut Tracer) -> bool {
    match tracer.step(WNOHANG) {
        Step::Event => true,
        Step::Idle => {
            thread::sleep(IDLE);
            true
        }
        Step::NoTracees => false,
    }
}

/// Sends `signal` to every tracee in `tracer`'s map.
fn signal_each(tracer: &Tracer, signal: i32) {
    for &pid in tracer.tracees.keys() {
        // SAFETY: a plain signal; the pid is a tracee not yet reaped, so it is still this run's.
        unsafe { kill(pid, signal) };
    }
}
