//! `watch_run`: watch a started run until it ends or Tensile stops it.
//!
//! No sibling unit tests: it waits on and signals a real process, which a unit test may not. Its decisions
//! (`HangWatch`, `exit_outcome`, `alive_line`) have their own; it is proved by the integration tests in
//! `tests/run_logged.rs`.

use std::fs;
use std::io::{self, Write};
use std::os::unix::process::ExitStatusExt;
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use crate::alive_line::alive_line;
use crate::cpu_ledger::CpuLedger;
use crate::exit_outcome::exit_outcome;
use crate::hang_watch::HangWatch;
use crate::outcome::Outcome;
use crate::run_spec::RunSpec;
use crate::sample_tree_cpu::sample_tree_cpu;
use crate::stop_cause::StopCause;
use crate::stop_tree::stop_tree;

/// Every `spec.tick` until `child` exits: samples the tree's CPU and the log's length, stops the tree when the hang
/// watch calls it hung or the run passes `spec.limit` (hung is checked first), and prints the alive line to stderr
/// every `spec.alive_every`. Returns the outcome and the tree's CPU time, `None` when no table read succeeded.
/// A failed wait on the child stops the tree and is `CouldNotStart` naming the error.
pub(crate) fn watch_run(spec: &RunSpec, child: &mut Child, start: Instant) -> (Outcome, Option<Duration>) {
    let program = spec.cmd.program.to_string_lossy();
    let mut ledger = CpuLedger::default();
    let mut watch = HangWatch::new(spec.hang_window);
    let mut table_read = false;
    let mut output_len = 0;
    let mut alive_at = Duration::ZERO;
    let (status, stopped) = loop {
        match child.try_wait() {
            Ok(Some(status)) => break (Ok(status), None),
            Ok(None) => {}
            Err(error) => {
                let _ = stop_tree(child, spec.kill_grace, spec.tick);
                break (Err(error), None);
            }
        }
        let elapsed = start.elapsed();
        let tree_cpu = sample_tree_cpu(&mut ledger, child.id());
        table_read |= tree_cpu.is_some();
        // An unreadable log keeps the last length, so a failed read is never taken for output.
        output_len = fs::metadata(&spec.log).map_or(output_len, |meta| meta.len());
        if let Some(cause) = stop_cause(spec, &mut watch, elapsed, output_len, tree_cpu) {
            break (stop_tree(child, spec.kill_grace, spec.tick), Some(cause));
        }
        if spec.alive_every.is_some_and(|every| elapsed - alive_at >= every) {
            // Not `eprintln!`: it panics when stderr is closed (`tn ... 2>&1 | head` after head exits), and the panic
            // would leave the running tree unwatched and never stopped. A lost alive line costs nothing.
            let _ = writeln!(io::stderr(), "{}", alive_line(&program, elapsed, output_len));
            alive_at = elapsed;
        }
        thread::sleep(spec.tick);
    };
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), status.signal(), stopped),
        Err(error) => Outcome::CouldNotStart { reason: format!("could not wait for {program}: {error}") },
    };
    (outcome, table_read.then(|| ledger.total()))
}

/// Why the tree must be stopped now, if it must: hung first, then over the limit.
fn stop_cause(
    spec: &RunSpec,
    watch: &mut HangWatch,
    elapsed: Duration,
    output_len: u64,
    tree_cpu: Option<Duration>,
) -> Option<StopCause> {
    if watch.observe(elapsed, output_len, tree_cpu) {
        return Some(StopCause::Hung);
    }
    spec.limit.is_some_and(|limit| elapsed >= limit).then_some(StopCause::OverLimit)
}
