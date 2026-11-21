//! Unwired: the seam with no lower crate wired in. `Wired` answers run through it until the runners lane publishes
//! its API.
use super::{Proving, RunOutcome, SeamError};
use crate::args::{ProvenArgs, RunArgs, StatusArgs};
use crate::report::CheckReport;
use std::path::Path;

/// Answers every verb "not built", naming the lane and API it waits on. It never runs, looks up or reads anything,
/// so no answer of this seam can be taken for a real one.
pub struct Unwired;

impl Proving for Unwired {
    fn checks(&self, _folder: &Path) -> Result<Vec<CheckReport>, SeamError> {
        Err(SeamError::NotBuilt { lane: "checks", api: "read and check every tensile.toml" })
    }

    fn status(&self, _folder: &Path, _args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        Err(SeamError::NotBuilt {
            lane: "receipts",
            api: "look up the receipt that answers each check and what changed since it",
        })
    }

    fn proven(&self, _folder: &Path, _args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        Err(SeamError::NotBuilt { lane: "receipts", api: "read proof at a commit from its own receipts" })
    }

    fn run(&self, _folder: &Path, _args: &RunArgs) -> Result<RunOutcome, SeamError> {
        Err(SeamError::NotBuilt { lane: "runners", api: "run a check and write its receipt" })
    }
}
