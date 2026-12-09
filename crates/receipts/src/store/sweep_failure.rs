//! `SweepFailure`: one thing a store sweep failed to remove or to list (spec s6 `ccjin clean`).
//!
//! No sibling unit tests: plain data with no behaviour, so a test of its fields could not fail. It is proved by
//! `tests/zone/store_sweep_report.rs`.

/// A file or folder the sweep could not remove, or a folder it could not list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SweepFailure {
    /// Relative to `.jin/` and `/`-separated, as `Swept::removed` is.
    pub path: String,
    /// The error's text.
    pub why: String,
}
