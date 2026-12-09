use std::path::PathBuf;

use super::ClaimArg;

/// `ccjin reproduce`'s options: a receipt to run again, or a check run at a commit against a claimed number.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReproduceArgs {
    /// The receipt id whose run is repeated; set only without `check` and `claim`.
    pub receipt: Option<String>,
    /// The check id run for a claim.
    pub check: Option<String>,
    /// The commit the claim's check runs at, or the commit a receipt is reproduced at instead of its own.
    pub at: Option<String>,
    pub claim: Option<ClaimArg>,
    /// How far a number may move and still agree, as a fraction (0.6 for 60%); `None` takes receipts' default.
    pub tolerance: Option<f64>,
    pub json: bool,
    /// Cargo's download cache for the reproduction, kept between runs: set by dispatch from the state folder, never
    /// parsed from the command line. `None` leaves the run a cold cache under its own scratch.
    pub cargo_home: Option<PathBuf>,
}
