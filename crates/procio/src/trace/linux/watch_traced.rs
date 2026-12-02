//! `watch_traced`: watch a traced run until it ends or Jin stops it, keeping every tracee moving, then stop what
//! it left running.
//!
//! No sibling unit tests: it waits on and signals live tracees, which a unit test may not. Its decisions
//! (`HangWatch`, `StopCause::now`, `exit_outcome`, `alive_line`) have their own; it is proved by
//! `tests/trace_linux.rs` on Linux.

use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

use crate::alive_line::alive_line;
use crate::copy_log_to_stderr::copy_log_to_stderr;
use crate::cpu_ledger::CpuLedger;
use crate::exit_outcome::exit_outcome;
use crate::hang_watch::HangWatch;
use crate::outcome::Outcome;
use crate::output_bytes::output_bytes;
use crate::read_process_table::read_process_table;
use crate::run_spec::RunSpec;
use crate::sample_tree_cpu::sample_tree_cpu;
use crate::stop_cause::StopCause;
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
pub(crate) fn watch_traced(spec: &RunSpec, tracer: &mut Tracer, start: Instant) -> (Outcome, Option<Duration>) {
    let program = spec.cmd.program.to_string_lossy();
    let mut tick = Tick {
        ledger: CpuLedger::default(),
        watch: HangWatch::new(spec.hang_window),
        table_read: false,
        lens: (0, 0),
        copied: 0,
        copied_err: 0,
        alive_at: Duration::ZERO,
    };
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
            let (cause, elapsed) = tick.sample(spec, &program, tracer.root as u32, start);
            if cause.is_some() {
                break cause;
            }
            next_tick = elapsed + spec.tick;
        }
        if step == Step::Idle {
            thread::sleep(IDLE);
        }
    };
    if !tracer.tracees.is_empty() {
        // Called every stop round (about each `IDLE`), so it reads the output's length only when a line is due.
        stop_traced(tracer, spec.kill_grace, || {
            tick.alive(spec, &program, start.elapsed(), |tick| {
                tick.lens = output_bytes(&spec.log, spec.stderr_log.as_deref(), tick.lens);
                tick.lens.0.saturating_add(tick.lens.1)
            })
        });
    }
    // The last copying tick misses what the program wrote after it, and what it or its leftovers wrote while being
    // stopped; this copy takes the log, then the stderr log, to its last byte as the run ends.
    if spec.pass_through {
        copy_log_to_stderr(&spec.log, tick.copied);
        if let Some(path) = spec.stderr_log.as_deref() {
            copy_log_to_stderr(path, tick.copied_err);
        }
    }
    let outcome = match tracer.root_end {
        Some(WaitEvent::Exited { code }) => exit_outcome(Some(code), None, stopped),
        Some(WaitEvent::Killed { signal }) => exit_outcome(None, Some(signal), stopped),
        _ => Outcome::CouldNotStart { reason: format!("could not wait for {program}") },
    };
    (outcome, tick.table_read.then(|| tick.ledger.total()))
}

/// What the ticks carry from one to the next, as `watch_run` keeps it.
struct Tick {
    ledger: CpuLedger,
    watch: HangWatch,
    table_read: bool,
    lens: (u64, u64),
    copied: u64,
    copied_err: u64,
    alive_at: Duration,
}

impl Tick {
    /// One tick of the run rooted at `root`, as `watch_run` takes it: returns why the run must be stopped now, if
    /// it must, and the time since `start` the tick was taken at.
    fn sample(&mut self, spec: &RunSpec, program: &str, root: u32, start: Instant) -> (Option<StopCause>, Duration) {
        let read_from = start.elapsed();
        let rows = read_process_table();
        let elapsed = start.elapsed();
        let tree_cpu = rows.map(|rows| sample_tree_cpu(&mut self.ledger, &rows, root));
        self.table_read |= tree_cpu.is_some();
        self.lens = output_bytes(&spec.log, spec.stderr_log.as_deref(), self.lens);
        let output_len = self.lens.0.saturating_add(self.lens.1);
        if spec.pass_through {
            self.copied = copy_log_to_stderr(&spec.log, self.copied);
            self.copied_err = spec.stderr_log.as_deref().map_or(0, |path| copy_log_to_stderr(path, self.copied_err));
        }
        let cause = StopCause::now(spec, &mut self.watch, read_from..elapsed, output_len, tree_cpu);
        if cause.is_none() {
            self.alive(spec, program, elapsed, |_| output_len);
        }
        (cause, elapsed)
    }

    /// Prints the alive line when one is due at `elapsed` (`spec.alive_every` since the last), and returns whether
    /// it printed. `len` gives the output's length, and is asked only when the line is due.
    fn alive(&mut self, spec: &RunSpec, program: &str, elapsed: Duration, len: impl FnOnce(&mut Self) -> u64) -> bool {
        if !spec.alive_every.is_some_and(|every| elapsed - self.alive_at >= every) {
            return false;
        }
        // Not `eprintln!`: it panics when stderr is closed (`ccjin ... 2>&1 | head` after head exits), and the
        // panic would leave the running tree unwatched and never stopped. A lost alive line costs nothing.
        let _ = writeln!(io::stderr(), "{}", alive_line(program, elapsed, len(self)));
        self.alive_at = elapsed;
        true
    }
}
