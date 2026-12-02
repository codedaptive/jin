//! `HangWatch::observe`: take one sample and say whether the run is hung.

use std::ops::Range;
use std::time::Duration;

use crate::hang_watch::HangWatch;

impl HangWatch {
    /// `read` is the span, from the run's start, within which the CPU was read (`start` just before the read, `end`
    /// just after), `output_len` the output's length in bytes (the log's, plus the stderr log's when the run has
    /// one), `tree_cpu` the tree's CPU time or `None` when it could not be read. True when the output has not changed
    /// for a whole window and the CPU used across that window is under 1% of it.
    ///
    /// The CPU is measured across the window, not per sample: a sample's CPU can step in coarse units (whole seconds
    /// in some `ps` output), so a per-sample rate would read a busy process as idle between its steps. The anchor is
    /// the newest sample whose read ended at least a window before this read started. Both readings happened
    /// somewhere inside their spans, so `read.start - anchor_end` (zero when the anchor is this read itself, as with
    /// a zero window) is never longer than the true time between them: the run is called hung only when it provably
    /// used under 1% across a span provably at least a window long. Erring this way can delay a Hung by up to the
    /// lengths of this read and the anchor's read together, and never calls a busy run hung. No CPU use, not even
    /// none, is under 1% of a zero span, so a zero window never calls a run hung.
    ///
    /// Output growth and an unreadable CPU both clear the samples, so quiet starts again at this read (at the next
    /// readable sample if the CPU was unreadable), and a run whose CPU cannot be read is never called hung.
    pub(crate) fn observe(&mut self, read: Range<Duration>, output_len: u64, tree_cpu: Option<Duration>) -> bool {
        if self.output_len != Some(output_len) {
            self.output_len = Some(output_len);
            self.samples.clear();
        }
        let Some(cpu) = tree_cpu else {
            self.samples.clear();
            return false;
        };
        self.samples.push_back((read.start, read.end, cpu));
        // Older samples than the anchor can never be the anchor again.
        let Some(anchor) =
            self.samples.iter().rposition(|&(_, then_end, _)| read.start.saturating_sub(then_end) >= self.window)
        else {
            return false;
        };
        self.samples.drain(..anchor);
        let (_, anchor_end, anchor_cpu) = self.samples[0];
        cpu.saturating_sub(anchor_cpu).saturating_mul(100) < read.start.saturating_sub(anchor_end)
    }
}
