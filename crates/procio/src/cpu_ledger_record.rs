//! `CpuLedger::record`: take one sample of the process table into the ledger.

use crate::cpu_ledger::CpuLedger;
use crate::process_row::ProcessRow;

impl CpuLedger {
    /// Records the CPU time of each row whose pid is in `tree`. A process's CPU time only goes up, so a reading
    /// lower than the one held for its pid is a new process that reused the pid: the held reading is banked and the
    /// new one held, so the new process is counted from its own start rather than reading idle until it passes the
    /// old one.
    pub(crate) fn record(&mut self, rows: &[ProcessRow], tree: &[u32]) {
        for row in rows.iter().filter(|row| tree.contains(&row.pid)) {
            let held = self.held.entry(row.pid).or_default();
            if row.cpu < *held {
                self.banked += *held;
            }
            *held = row.cpu;
        }
    }
}
