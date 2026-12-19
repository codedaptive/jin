//! `Tick`: what the unix watch loops (`watch_run`, and Linux's `watch_traced`) carry from one tick to the next.
//!
//! No sibling unit tests: its methods read the process table's rows, the clock and the log files, and write
//! stderr, which a unit test may not. Its decisions (`HangWatch`, `StopCause::now`, `alive_line`) have their own;
//! it is proved with the watchers by the integration tests in `tests/run_logged.rs` and, on Linux,
//! `tests/trace_linux.rs`.

use std::time::Duration;

use crate::cpu_ledger::CpuLedger;
use crate::hang_watch::HangWatch;

pub(crate) struct Tick {
    pub(super) ledger: CpuLedger,
    pub(super) watch: HangWatch,
    pub(super) table_read: bool,
    pub(super) lens: (u64, u64),
    pub(super) copied: u64,
    pub(super) copied_err: u64,
    pub(super) alive_at: Duration,
    pub(crate) told: crate::told_stop::ToldStop,
}
