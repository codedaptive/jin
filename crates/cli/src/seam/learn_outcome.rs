//! LearnOutcome: what one check's learning run found (spec s8, "A learning run").
use crate::report::{CheckReport, Problem};

/// One check's learning run: its report, the paths it read that its cover leaves out, the programs whose reads were
/// not seen, and the error that kept its reads from being sorted.
#[derive(Debug, Clone, PartialEq)]
pub struct LearnOutcome {
    /// The run's verdict, wall time and reason, with one note per path it read that the check's `ignore` takes out.
    pub report: CheckReport,
    /// One problem per path the run read that the check's cover leaves out, at the check, with its `also` fix.
    pub left_out: Vec<Problem>,
    /// Each program whose reads the tracer did not see, and why.
    pub unseen: Vec<procio::Unseen>,
    /// Why the run's reads could not be sorted against the cover, when they could not.
    pub read_error: Option<String>,
    /// The check's second learning run compiled again, so a program the system protects cannot be avoided by another
    /// path (spec s8).
    pub rebuilt: bool,
}
