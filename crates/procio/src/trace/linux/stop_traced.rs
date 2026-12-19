use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

use crate::stop_requests::remaining_grace;
use crate::trace::linux::kill_wait_line::kill_wait_line;
use crate::trace::linux::step::Step;
use crate::trace::linux::sys::{kill, SIGKILL, SIGTERM, WNOHANG};
use crate::trace::linux::tracer::Tracer;
use crate::trace::linux::watch_traced::IDLE;

pub(crate) fn stop_traced(tracer: &mut Tracer, grace: Duration, mut alive: impl FnMut() -> bool) {
    if !remaining_grace(grace).is_zero() {
        signal_each(tracer, SIGTERM);
    }
    let start = Instant::now();
    while !tracer.tracees.is_empty() && !remaining_grace(grace.saturating_sub(start.elapsed())).is_zero() {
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
            let _ = writeln!(io::stderr(), "{}", kill_wait_line(&ids));
        }
        if !step_once(tracer) {
            return;
        }
    }
}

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

fn signal_each(tracer: &Tracer, signal: i32) {
    for &pid in tracer.tracees.keys() {
        // SAFETY: a plain signal; the pid is a tracee not yet reaped, so it is still this run's.
        unsafe { kill(pid, signal) };
    }
}
