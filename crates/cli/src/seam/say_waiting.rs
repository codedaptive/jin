//! say_waiting: the line a caller waiting on a run lock writes to stderr (spec s11).
//! No sibling test: its one effect is a line on the process's stderr, which a unit test cannot read without
//! capturing the process's own stderr.
use std::io::Write;
use std::time::Duration;

/// Writes `ccjin: waiting for the run already going in this folder` to stderr. Its callers hand it to the lock's wait
/// (`run_locked_staged`, `write_back_narrowed_locked_parallel`, `remove_agreeing_locked_parallel`, `publish_staged_locked`),
/// which calls it once per `WAIT_LINE_EVERY` while another run holds the lock, so nothing above takes the wait for a
/// hang.
pub(super) fn say_waiting(_waited: Duration) {
    // A line that cannot be written to stderr changes nothing about the run.
    let _ = writeln!(std::io::stderr(), "ccjin: waiting for the run already going in this folder");
}
