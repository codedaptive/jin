//! `Tick::finish`: the last pass-through copy as a run ends, and the tree's CPU time.
//!
//! No sibling unit tests: it reads the log files and writes stderr, which a unit test may not. The copy is
//! `copy_log_to_stderr`'s and the total `CpuLedger::total`'s, which have their own; it is proved with the watchers by
//! their integration tests.

use std::time::Duration;

use crate::copy_log_to_stderr::copy_log_to_stderr;
use crate::run_spec::RunSpec;
use crate::tick::Tick;

impl Tick {
    /// With `spec.pass_through`, copies the rest of the log and then of the stderr log to stderr. Returns the tree's
    /// CPU time, `None` when no tick read the process table.
    pub(crate) fn finish(&self, spec: &RunSpec) -> Option<Duration> {
        // The last copying tick misses what the program wrote after it, and what it or its leftovers wrote while
        // being stopped; this copy takes the log, then the stderr log, to its last byte as the run ends.
        if spec.pass_through {
            copy_log_to_stderr(&spec.log, self.copied);
            if let Some(path) = spec.stderr_log.as_deref() {
                copy_log_to_stderr(path, self.copied_err);
            }
        }
        self.table_read.then(|| self.ledger.total())
    }
}
