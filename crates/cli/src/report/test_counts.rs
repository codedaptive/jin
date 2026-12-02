//! TestCounts: how many tests a run passed, failed and skipped.

/// The test counts of one run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TestCounts {
    pub passed: u64,
    pub failed: u64,
    pub skipped: u64,
}
