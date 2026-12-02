//! `watch_run`: watch a started run until it ends or Jin stops it, then stop what it left running.
//!
//! No sibling unit tests: it waits on and signals a real process, which a unit test may not. Its decisions
//! (`HangWatch`, `StopCause::now`, `RootState`, `exit_outcome`, `alive_line`) have their own. Its tick is `Tick`'s
//! (`sample`, `alive`, `finish`), shared with Linux's `watch_traced`; `Tick` has no unit tests of its own, since it
//! reads the process table's rows, the clock and the log files and writes stderr. Both are proved by the integration
//! tests in `tests/run_logged.rs`.

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, ExitStatus};
use std::thread;
use std::time::{Duration, Instant};

use crate::exit_outcome::exit_outcome;
use crate::outcome::Outcome;
use crate::process_row::ProcessRow;
use crate::read_process_table::read_process_table;
use crate::root_state::RootState;
use crate::run_spec::RunSpec;
use crate::stop_tree::stop_tree;
use crate::tick::Tick;

/// Every `spec.tick`, reads the process table once. When the child's row shows it has exited (a zombie), stops
/// what it left running with `stop_tree`, which reaps it after. While it runs: samples the tree's CPU (timed from
/// just before the table read to just after the end check, the span the hang watch is given) and the
/// output's length (the bytes in the log and the stderr log together, see `output_bytes`), stops the tree when the
/// hang watch calls it hung or the run passes `spec.limit` (hung is checked first), and prints the alive line to
/// stderr every `spec.alive_every`. With `spec.pass_through`, each tick that finds the child not ended copies what
/// the log gained since the last copy to stderr, then what the stderr log gained, before the stop check (so the tick
/// that stops the run copies too), and once the loop ends one last copy drains the rest; with a stderr log, the
/// order between the two streams within a tick is not kept. Returns the outcome and the tree's CPU time, `None` when
/// no tree sample was taken.
///
/// The outcome is the program's own exit or signal; a leftover stop never makes it `Hung` or `OverLimit`. When the
/// table shows the child, it is not reaped before the leftover stop, so the tree is found while the child's pid and
/// group id are still its own. Limit: when the table cannot show it (no row for it, or the table cannot be read),
/// `try_wait` decides whether it has ended and reaps it, and its leftovers are then not stopped, since after the reap
/// its tree cannot be found safely. A failed wait on the child is `CouldNotStart` naming the error; a failed
/// `try_wait` stops nothing, since the child may already be reaped and its pid a stranger's.
pub(crate) fn watch_run(spec: &RunSpec, child: &mut Child, start: Instant) -> (Outcome, Option<Duration>) {
    let program = spec.cmd.program.to_string_lossy();
    let root = child.id();
    let mut tick = Tick::new(spec.hang_window);
    let (status, stopped) = loop {
        let read_from = start.elapsed();
        let rows = read_process_table();
        if let Some(status) = ended(spec, child, rows.as_deref()) {
            break (status, None);
        }
        let (cause, _) = tick.sample(spec, &program, root, rows, read_from, start);
        if let Some(cause) = cause {
            break (stop_tree(child, spec.kill_grace, spec.tick), Some(cause));
        }
        thread::sleep(spec.tick);
    };
    let cpu = tick.finish(spec);
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), status.signal(), stopped),
        Err(error) => Outcome::CouldNotStart { reason: format!("could not wait for {program}: {error}") },
    };
    (outcome, cpu)
}

/// The child's exit status once it has ended, `None` while it runs. A zombie row in `rows` means it has exited:
/// its leftovers are stopped and it is reaped. With no table, or no row for the child, `try_wait` decides, and
/// nothing is stopped: the child may already be reaped, so its pid may be a stranger's. A failed `try_wait` is
/// returned as the error.
fn ended(spec: &RunSpec, child: &mut Child, rows: Option<&[ProcessRow]>) -> Option<io::Result<ExitStatus>> {
    match rows.map(|rows| RootState::of(rows, child.id())) {
        Some(RootState::Running) => None,
        Some(RootState::Ended) => Some(stop_tree(child, spec.kill_grace, spec.tick)),
        None | Some(RootState::Missing) => child.try_wait().transpose(),
    }
}
