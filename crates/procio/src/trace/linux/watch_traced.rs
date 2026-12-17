//! `watch_traced`: watch a traced run until it ends or Jin stops it, keeping every tracee moving, then stop what
//! it left running.
//!
//! No sibling unit tests: it waits on and signals live tracees, which a unit test may not. Its decisions
//! (`HangWatch`, `StopCause::now`, `exit_outcome`, `alive_line`) have their own. Its tick is `Tick`'s (`sample`,
//! `alive`, `finish`), shared with `watch_run`; `Tick` has no unit tests of its own, since it reads the process
//! table's rows, the clock and the log files and writes stderr. Both are proved by `tests/trace_linux.rs` on Linux.

use std::thread;
use std::time::{Duration, Instant};

use crate::exit_outcome::exit_outcome;
use crate::outcome::Outcome;
use crate::output_len::output_len;
use crate::read_process_table::read_process_table;
use crate::run_spec::RunSpec;
use crate::tick::Tick;
use crate::trace::linux::step::Step;
use crate::trace::linux::stop_traced::stop_traced;
use crate::trace::linux::sys::WNOHANG;
use crate::trace::linux::tracer::Tracer;
use crate::trace::linux::wait_event::WaitEvent;

/// How long the watch loop, and `stop_traced`'s rounds, sleep when no tracee has changed. A tracee stopped at a
/// syscall waits for the tracer to resume it, so the sleep is that short: a stop waits for the sleep at most this
/// long (the tick's own work comes on top). The wait cannot block instead: a blocking `waitpid` has no time limit,
/// and the hang watch and the limit must still be checked every tick.
pub(crate) const IDLE: Duration = Duration::from_millis(1);

/// The traced twin of `watch_run`: the same tick (every `spec.tick`: the process table read once, the tree's CPU
/// sampled, the output's length, the pass-through copy, the hung and limit checks, the alive line), with the
/// tracer stepping between ticks to handle and resume each tracee's stops. The loop ends when the root ends, when
/// nothing is left to wait for, or when the tick stops the run; every tracee still left (the root's leftovers, or
/// the whole tree on a stop) is then stopped with `stop_traced`, the alive line going on while it waits, and one
/// last copy drains the pass-through. The outcome is the root's own exit or signal as `exit_outcome` reads it (a
/// stop's cause decides); a root whose end was never seen is `CouldNotStart`. Returns it and the tree's CPU time,
/// `None` when no tree sample was taken.
pub(crate) fn watch_traced(spec: &RunSpec, tracer: &mut Tracer, start: Instant, leftovers: &mut Vec<u32>) -> (Outcome, Option<Duration>) {
    let program = spec.cmd.program.to_string_lossy();
    let mut tick = Tick::new(spec.hang_window);
    let mut next_tick = Duration::ZERO;
    let stopped = loop {
        if tracer.root_end.is_some() {
            break None;
        }
        let step = tracer.step(WNOHANG);
        if step == Step::NoTracees {
            break None;
        }
        if start.elapsed() >= next_tick {
            let read_from = start.elapsed();
            let rows = read_process_table();
            let (cause, elapsed) = tick.sample(spec, &program, tracer.root as u32, rows, read_from, start);
            if cause.is_some() {
                break cause;
            }
            next_tick = elapsed + spec.tick;
        }
        if step == Step::Idle {
            thread::sleep(IDLE);
        }
    };
    if tracer.root_end.is_some() && !tracer.tracees.is_empty() {
        // The table lists processes, whereas ptrace also lists individual threads.
        if let Some(rows) = read_process_table() {
            leftovers.extend(rows.iter().filter(|r| !r.zombie && tracer.tracees.contains_key(&(r.pid as i32))).map(|r| r.pid));
        }
    }
    if !tracer.tracees.is_empty() {
        // Called every stop round, so it reads the output's length only when a line is due.
        stop_traced(tracer, spec.kill_grace, || {
            tick.alive(spec, &program, start.elapsed(), |tick| output_len(spec, &mut tick.lens))
        });
    }
    let cpu = tick.finish(spec);
    let outcome = match tracer.root_end {
        Some(WaitEvent::Exited { code }) => exit_outcome(Some(code), None, stopped),
        Some(WaitEvent::Killed { signal }) => exit_outcome(None, Some(signal), stopped),
        _ => Outcome::CouldNotStart { reason: format!("could not wait for {program}") },
    };
    (outcome, cpu)
}
