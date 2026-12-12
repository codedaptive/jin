//! `Swept`: what a store sweep removed and what it failed to remove (spec s6 `ccjin clean`).
//!
//! No sibling unit tests: plain data with no behaviour, so a test of its fields could not fail. It is proved by
//! `tests/zone/store_sweep_report.rs`.

use super::SweepFailure;

/// The result of `Store::sweep_report`. Every path is relative to `.jin/` and `/`-separated; each list holds the
/// logs first, then the moved results.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Swept {
    /// The files removed, the logs and the moved results each in name order; never a folder.
    pub removed: Vec<String>,
    /// What the sweep tried and failed to remove or to list, each with why, in the order the sweep met them. A path
    /// may be a folder: `logs`, `moved-results` or `moved-results/<folder>`.
    pub failed: Vec<SweepFailure>,
}
