//! `CpuLedger::total`: the tree's CPU time so far.

use std::time::Duration;

use crate::cpu_ledger::CpuLedger;

impl CpuLedger {
    /// The banked readings plus the sum of the held ones; it never drops between samples.
    pub(crate) fn total(&self) -> Duration {
        self.banked + self.held.values().sum::<Duration>()
    }
}
