//! Proving: the seam between the verbs and the lower crates. tn owns this trait: `Wired` answers every verb through
//! the checks, receipts and runners crates.
use super::{RunOutcome, SeamError, Shown};
use crate::args::{ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::CheckReport;
use std::path::Path;

/// Everything the verbs need from the lower crates, for the repository holding `folder`.
pub trait Proving {
    /// Every check declared in the repository holding `folder`, or the problems in its check files. `Wired` reads
    /// and checks every tracked tensile.toml with the checks crate (REQ-CHECKS).
    fn checks(&self, folder: &Path) -> Result<Vec<CheckReport>, SeamError>;

    /// The selected checks' answers from their receipts, with what changed since each; no check runs. `Wired`
    /// answers it from the receipts the store knows of; under `--here` it asks this machine's tools their versions
    /// (REQ-RECEIPTS).
    fn status(&self, folder: &Path, args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError>;

    /// The proof at `args.commit`, from that commit's own receipts. `Wired` reads any commit from the commit alone
    /// (but for the keys of a `signed` check, read from validation/tensile.pub at the trusted ref, `--trust` else
    /// main), through the receipts crate's proof at a commit; under `--here` it asks this machine's tools their versions,
    /// from the working folder (REQ-RECEIPTS).
    fn proven(&self, folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError>;

    /// Runs the selected checks, or the ad-hoc command in `args.adhoc`, where no receipt answers, writing a
    /// receipt per run. `Wired` runs each through the runners crate and keeps its receipt through the receipts
    /// crate's store and directory, one run at a time in the folder (REQ-RUNNERS, REQ-RECEIPTS).
    fn run(&self, folder: &Path, args: &RunArgs) -> Result<RunOutcome, SeamError>;

    /// One receipt for `args.target`: by its id, from validation/tensile/ or the store, or, for a declared check of
    /// that id, the receipt standing for the check's code now; its log or its test names only when asked. `None`
    /// when no receipt has that id and no check's receipt stands. It starts nothing. `Wired` answers it through the
    /// receipts crate's directory, store and standing (REQ-RECEIPTS).
    fn show(&self, folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError>;
}
