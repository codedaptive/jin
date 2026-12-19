//! `Tick::new`: the state before the first tick.
//!
//! No sibling unit tests: a new `Tick` is only read by its other methods, which read the clock, the process table's
//! rows and the log files and write stderr; it is proved with the watchers by their integration tests.

use std::time::Duration;

use crate::cpu_ledger::CpuLedger;
use crate::hang_watch::HangWatch;
use crate::tick::Tick;

impl Tick {
    /// No CPU read, a hang watch over `hang_window` with no samples, no table read, nothing seen or copied, and the
    /// last alive line at the run's start.
    pub(crate) fn new(hang_window: Duration) -> Self {
        Tick {
            ledger: CpuLedger::default(),
            watch: HangWatch::new(hang_window),
            table_read: false,
            lens: (0, 0),
            copied: 0,
            copied_err: 0,
            alive_at: Duration::ZERO,
            told: Default::default(),
        }
    }
}
