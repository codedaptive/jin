//! RunOutcome: what a run answered, and what it cost in raw output.
use crate::report::{CheckReport, Problem};
use crate::savings::RunCount;
use std::path::PathBuf;

/// The answer of `ccjin run`: one report per check it answered or ran, one count per run made or receipt that
/// answered (the counts also give each check its start and wall in the record of runs), and the problems that kept a
/// selected check from running.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunOutcome {
    pub reports: Vec<CheckReport>,
    /// The tokens-saved baseline, in the order the runs were made or answered.
    pub counts: Vec<RunCount>,
    /// The working-copy root whose `.jin/` holds the store this run opened, and with it the session ledger; None
    /// when nothing was opened.
    pub top: Option<PathBuf>,
    /// Each file under validation/jin/ that is not a receipt in a selected check's folder (spec s7), in the checks'
    /// order: that check is not run, and the answer exits 2 naming the file.
    pub problems: Vec<Problem>,
}
