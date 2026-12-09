//! RunOutcome: what a run answered, and what it cost in raw output.
use crate::report::CheckReport;
use crate::savings::RunCount;
use std::path::PathBuf;

/// The answer of `ccjin run`: one report per check, and one count per run made or receipt that answered; the
/// counts also give each check its start and wall in the record of runs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunOutcome {
    pub reports: Vec<CheckReport>,
    /// The tokens-saved baseline, in the order the runs were made or answered.
    pub counts: Vec<RunCount>,
    /// The working-copy root whose `.jin/` holds the store this run opened, and with it the session ledger; None
    /// when nothing was opened.
    pub top: Option<PathBuf>,
}
