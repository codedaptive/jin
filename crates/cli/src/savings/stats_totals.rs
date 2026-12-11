//! StatsTotals: the facts `ccjin stats` gives for one window.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// The facts `ccjin stats` gives for one window of the record of runs and savings.jsonl, over all of it or one
/// repository (spec s16).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StatsTotals {
    /// `ccjin run` calls recorded inside the window.
    pub calls: u64,
    /// Checks run: not answered, with a receipt.
    pub checks_run: u64,
    /// Checks answered from a receipt, each (place, check, receipt) counted at its first appearance only.
    pub checks_answered: u64,
    /// checks_answered * 100 / (checks_run + checks_answered), rounded down; 0 when both are 0.
    pub share_answered: u64,
    /// Answered checks with no measured wall: counted, not timed.
    pub answered_unmeasured: u64,
    /// Whole seconds of running: each line's union of run walls, summed, rounded half up once.
    pub seconds_running: u64,
    /// Whole seconds saved: each line's union of answered walls, summed, rounded half up once.
    pub seconds_saved: u64,
    /// Estimated tokens saved, from savings.jsonl inside the window.
    pub tokens_saved: u64,
}
