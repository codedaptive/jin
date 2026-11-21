//! Proving: the seam between the verbs and the lower crates. tn owns this trait: `Wired` answers `checks` and
//! `status`, and `proven` at a clean HEAD, through the checks, receipts and runners crates; `proven` at any other
//! commit waits on the receipts crate's read of a commit, and `run` waits on the runners crate.
use super::{RunOutcome, SeamError};
use crate::args::{ProvenArgs, RunArgs, StatusArgs};
use crate::report::CheckReport;
use std::path::Path;

/// Everything the verbs need from the lower crates, for the repository holding `folder`.
pub trait Proving {
    /// Every check declared in the repository holding `folder`, or the problems in its check files. `Wired` reads
    /// and checks every tracked tensile.toml with the checks crate (REQ-CHECKS).
    fn checks(&self, folder: &Path) -> Result<Vec<CheckReport>, SeamError>;

    /// The selected checks' answers from their receipts, with what changed since each; nothing runs. `Wired`
    /// answers it from the receipts the store knows of (REQ-RECEIPTS).
    fn status(&self, folder: &Path, args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError>;

    /// The proof at `args.commit`, from that commit's own receipts. `Wired` answers it when the commit is HEAD and
    /// the folder is clean; any other commit waits on the receipts crate: read proof at a commit from its own
    /// receipts (REQ-RECEIPTS).
    fn proven(&self, folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError>;

    /// Runs the selected checks, or the ad-hoc command in `args.adhoc`, where no receipt answers, writing a
    /// receipt per run. Waits on the runners crate: run a check and write its receipt (REQ-RUNNERS).
    fn run(&self, folder: &Path, args: &RunArgs) -> Result<RunOutcome, SeamError>;
}
