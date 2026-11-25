//! `HangWatch::observe`: take one sample and say whether the run is hung.

use std::time::Duration;

use crate::hang_watch::HangWatch;

impl HangWatch {
    /// `at` is the time since the run started, `output_len` the output's length in bytes (the log's, plus the stderr
    /// log's when the run has one), `tree_cpu` the tree's CPU time or `None` when it could not be read. True when the
    /// output has not changed for a whole window and the CPU used across that window is under 1% of it.
    ///
    /// The CPU is measured across the window, not per sample: a sample's CPU can step in coarse units (whole seconds
    /// in some `ps` output), so a per-sample rate would read a busy process as idle between its steps. Output growth
    /// and an unreadable CPU both clear the samples, so quiet starts again at `at` (at the next readable sample if
    /// the CPU was unreadable), and a run whose CPU cannot be read is never called hung.
    pub(crate) fn observe(&mut self, at: Duration, output_len: u64, tree_cpu: Option<Duration>) -> bool {
        if self.output_len != Some(output_len) {
            self.output_len = Some(output_len);
            self.samples.clear();
        }
        let Some(cpu) = tree_cpu else {
            self.samples.clear();
            return false;
        };
        self.samples.push_back((at, cpu));
        // The anchor is the newest sample at least a window old; older ones can never be the anchor again.
        let Some(anchor) = self.samples.iter().rposition(|&(then, _)| at.saturating_sub(then) >= self.window)
        else {
            return false;
        };
        self.samples.drain(..anchor);
        let (anchor_at, anchor_cpu) = self.samples[0];
        cpu.saturating_sub(anchor_cpu).saturating_mul(100) < at - anchor_at
    }
}
