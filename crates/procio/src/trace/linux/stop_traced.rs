use std::collections::HashSet;
use std::io::{self, Write};
use std::thread;
use std::time::Instant;

use crate::trace::linux::kill_wait_line::kill_wait_line;
use crate::trace::linux::step::Step;
use crate::trace::linux::sys::{kill, SIGKILL, SIGTERM, WNOHANG};
use crate::trace::linux::tracer::Tracer;
use crate::trace::linux::wait_event::WaitEvent;
use crate::trace::linux::watch_traced::IDLE;

pub(crate) fn stop_traced(tracer: &mut Tracer, grace: Option<Instant>, mut alive: impl FnMut() -> bool) -> bool {
    signal_tracees(
        tracer,
        grace,
        || (Instant::now(), crate::kill_requested()),
        |pid, signal| {
            // SAFETY: a plain signal; the pid is a tracee not yet reaped, so it is still this run's.
            unsafe { kill(pid, signal) };
        },
        |tracer, killing| {
            if alive() && killing {
                let ids: Vec<_> = tracer.tracees.keys().copied().collect();
                let _ = writeln!(io::stderr(), "{}", kill_wait_line(&ids));
            }
            step_once(tracer)
        },
    )
}

fn signal_tracees(
    tracer: &mut Tracer,
    grace: Option<Instant>,
    clock: impl Fn() -> (Instant, bool),
    mut signal: impl FnMut(i32, i32),
    mut advance: impl FnMut(&mut Tracer, bool) -> bool,
) -> bool {
    let exited = |tracer: &Tracer| matches!(tracer.root_end, Some(WaitEvent::Exited { .. }));
    let open = || grace.is_some_and(|end| {
        let (now, kill) = clock();
        !kill && now < end
    });
    let mut termed = HashSet::new();
    'grace: while !tracer.tracees.is_empty() && open() {
        for &pid in tracer.tracees.keys().filter(|&&pid| termed.insert(pid)) {
            if !open() {
                break 'grace;
            }
            signal(pid, SIGTERM);
        }
        if !advance(tracer, false) {
            return exited(tracer);
        }
    }
    let early = exited(tracer);
    while !tracer.tracees.is_empty() {
        for &pid in tracer.tracees.keys() {
            signal(pid, SIGKILL);
        }
        if !advance(tracer, true) {
            break;
        }
    }
    early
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

#[cfg(test)]
#[path = "stop_traced_tests.rs"]
mod tests;
