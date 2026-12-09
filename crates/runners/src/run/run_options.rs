//! `RunOptions`: what a caller asks of one run beyond the check itself.

/// The caller's choices for one run of a check.
#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    /// Narrows a check to these tests when its runner has a named-set command (cargo's `failed_command`, swift's
    /// `filter_command`) and its run starts the tool; other checks, and a run that does not start its tool
    /// (`make pytest`), run whole. Whether a run narrowed is `narrows`.
    pub names: Vec<String>,
    /// Run in a copy of every entry git sees, as read for the before hash, rather than the working folder (spec s8
    /// `--sealed`).
    pub sealed: bool,
    /// The check's last list of test names, which the caller reads (e.g. `receipts::read_test_list`); `None` when
    /// there is none.
    pub last_tests: Option<Vec<String>>,
    /// The covered code the caller read at this check's own start for its receipt key, never a read shared across
    /// earlier runs, which would be stale; `None` to read it at the start of the run. A run not given its package
    /// paths resolves them from it; `measure::run_measure_and_versions_from` takes the before read with its package
    /// paths instead.
    pub before: Option<crate::cover::CoveredCode>,
}
