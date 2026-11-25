//! RunOutcome: what a run answered, and what it cost in raw output.
use crate::report::CheckReport;
use crate::savings::RunCount;

/// The answer of `ccjin run`: one report per check, and one count per run made or receipt that answered.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunOutcome {
    pub reports: Vec<CheckReport>,
    /// The tokens-saved baseline, in the order the runs were made or answered.
    pub counts: Vec<RunCount>,
}
