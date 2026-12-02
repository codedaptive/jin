//! `Tick::sample`: one tick of a watched run, from a process table the caller has read.
//!
//! No sibling unit tests: it reads the clock and the log files and writes stderr, which a unit test may not. Its
//! decisions (`sample_tree_cpu`, `StopCause::now`, `alive_line`) have their own; it is proved with the watchers by
//! their integration tests.

use std::time::{Duration, Instant};

use crate::copy_log_to_stderr::copy_log_to_stderr;
use crate::output_bytes::output_bytes;
use crate::process_row::ProcessRow;
use crate::run_spec::RunSpec;
use crate::sample_tree_cpu::sample_tree_cpu;
use crate::stop_cause::StopCause;
use crate::tick::Tick;

impl Tick {
    /// One tick of the run rooted at `root`, `rows` the process table read from `read_from` (time since `start`),
    /// `None` when it could not be read. Takes the time, samples the tree's CPU from `rows`, reads the output's
    /// length, with `spec.pass_through` copies what the log and then the stderr log gained to stderr, and asks
    /// `StopCause::now` with the CPU read timed from `read_from` to now; when the run goes on, prints the alive line
    /// if one is due. Returns why the run must be stopped now, if it must, and the time since `start` the tick was
    /// taken at.
    pub(crate) fn sample(
        &mut self,
        spec: &RunSpec,
        program: &str,
        root: u32,
        rows: Option<Vec<ProcessRow>>,
        read_from: Duration,
        start: Instant,
    ) -> (Option<StopCause>, Duration) {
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
}
