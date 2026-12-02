//! `LearnRun`: what a learning run of one check gives (spec s8, "A learning run").
//!
//! No sibling unit tests: a struct of fields holds no logic.

use crate::CheckRun;

/// One check run once, whole, under procio's tracer, and the tracked paths it read that its cover leaves out.
#[derive(Debug, Clone, PartialEq)]
pub struct LearnRun {
    /// The run as `run_check_with` gives it: its verdict (`hung`, `broken` and `not available` stay distinct), with
    /// no rerun of failing tests and no receipt written.
    pub run: CheckRun,
    /// The paths git tracks that the run read and the check's cover leaves out, repository-relative with `/` and
    /// sorted: never Jin's own (`checks::is_never_covered`), the runner's way-finding files or the check's results
    /// file. `ignore` does not keep a path out of it when the cover leaves the path out. A folder all of whose
    /// tracked files are here is named once, as the folder. Empty for a run that never started.
    pub left_out: Vec<String>,
    /// The tracked paths the run read that the cover holds and the check's `ignore` takes out, sorted: a note under
    /// the check, never an `also` line. Empty for a run that never started.
    pub ignored: Vec<String>,
    /// Each program whose reads the tracer did not see, and why, as procio gives it; empty when the tracer saw every
    /// program that started. A run that never started has no entry here: `run.report` is `None` for it, which means
    /// the run was not seen.
    pub unseen: Vec<procio::Unseen>,
    /// The error that kept the reads from being sorted (the folder read, a package cover that cannot be resolved, or
    /// the runner's way-finding read), as given; `left_out` and `ignored` are then empty. `None` for a run that never
    /// started.
    pub read_error: Option<String>,
}
