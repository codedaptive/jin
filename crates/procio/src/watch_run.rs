//! `watch_run`: watch a started run until it ends or Jin stops it, then stop what it left running.
//!
//! No sibling unit tests: it waits on and signals a real process, which a unit test may not. Its decisions
//! (`HangWatch`, `StopCause::now`, `RootState`, `exit_outcome`, `alive_line`) have their own; it is proved by the
//! integration tests in `tests/run_logged.rs`.

use std::io::{self, Write};
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, ExitStatus};
use std::thread;
use std::time::{Duration, Instant};

use crate::alive_line::alive_line;
use crate::copy_log_to_stderr::copy_log_to_stderr;
use crate::cpu_ledger::CpuLedger;
use crate::exit_outcome::exit_outcome;
use crate::hang_watch::HangWatch;
use crate::outcome::Outcome;
use crate::output_bytes::output_bytes;
use crate::process_row::ProcessRow;
use crate::read_process_table::read_process_table;
use crate::root_state::RootState;
use crate::run_spec::RunSpec;
use crate::sample_tree_cpu::sample_tree_cpu;
use crate::stop_cause::StopCause;
use crate::stop_tree::stop_tree;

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
    let mut ledger = CpuLedger::default();
    let mut watch = HangWatch::new(spec.hang_window);
    let mut table_read = false;
    let mut lens = (0, 0);
    let mut copied = 0u64;
    let mut copied_err = 0u64;
    let mut alive_at = Duration::ZERO;
    let (status, stopped) = loop {
        let read_from = start.elapsed();
        let rows = read_process_table();
        if let Some(status) = ended(spec, child, rows.as_deref()) {
            break (status, None);
        }
        let elapsed = start.elapsed();
        let tree_cpu = rows.map(|rows| sample_tree_cpu(&mut ledger, &rows, root));
        table_read |= tree_cpu.is_some();
        lens = output_bytes(&spec.log, spec.stderr_log.as_deref(), lens);
        let output_len = lens.0.saturating_add(lens.1);
        if spec.pass_through {
            copied = copy_log_to_stderr(&spec.log, copied);
            copied_err = spec.stderr_log.as_deref().map_or(0, |path| copy_log_to_stderr(path, copied_err));
        }
        if let Some(cause) = StopCause::now(spec, &mut watch, read_from..elapsed, output_len, tree_cpu) {
            break (stop_tree(child, spec.kill_grace, spec.tick), Some(cause));
        }
        if spec.alive_every.is_some_and(|every| elapsed - alive_at >= every) {
            // Not `eprintln!`: it panics when stderr is closed (`ccjin ... 2>&1 | head` after head exits), and the
            // panic would leave the running tree unwatched and never stopped. A lost alive line costs nothing.
            let _ = writeln!(io::stderr(), "{}", alive_line(&program, elapsed, output_len));
            alive_at = elapsed;
        }
        thread::sleep(spec.tick);
    };
    // The last copying tick misses what the program wrote after it, and what it or its leftovers wrote while being
    // stopped; this copy takes the log, then the stderr log, to its last byte as the run ends.
    if spec.pass_through {
        copy_log_to_stderr(&spec.log, copied);
        if let Some(path) = spec.stderr_log.as_deref() {
            copy_log_to_stderr(path, copied_err);
        }
    }
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), status.signal(), stopped),
        Err(error) => Outcome::CouldNotStart { reason: format!("could not wait for {program}: {error}") },
    };
    (outcome, table_read.then(|| ledger.total()))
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
