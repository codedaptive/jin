//! ReproduceReport: the facts of one `tn reproduce` answer.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.
use super::{CheckReport, PastNumber};

/// What `tn reproduce` answers (spec s14): the second run's check answer and how it compared with what it repeated.
#[derive(Debug, Clone, PartialEq)]
pub struct ReproduceReport {
    /// The second run's answer for the check: its verdict, numbers and the receipt it wrote, if any.
    pub check: CheckReport,
    /// What the run repeated: a receipt, by its id, or a claim.
    pub repeats: receipts::Repeated,
    /// How far apart two numbers may be, as a fraction: 0.1 is 10%.
    pub tolerance: f64,
    /// Whether the second run agreed with what it repeated.
    pub agreed: bool,
    /// Each first number the second run did not reproduce within the tolerance, in the first's order.
    pub past: Vec<PastNumber>,
    /// Why the receipt cannot be reproduced from its commit, when it cannot: the run wrote no receipt.
    pub cannot: Option<String>,
    /// Why the run's receipt was not written, when it was not: the code it ran is not the folder's code now, and
    /// this build keeps a reproduce receipt only then.
    pub unkept: Option<String>,
}
