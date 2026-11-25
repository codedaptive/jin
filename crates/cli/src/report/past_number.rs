//! PastNumber: a number a reproduce did not reproduce.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// A number past the tolerance in `ccjin reproduce` (spec s14): the first value, from the receipt repeated or the
/// claim, and the second run's number of the same name.
#[derive(Debug, Clone, PartialEq)]
pub struct PastNumber {
    /// The first value: the repeated receipt's number, or the claim.
    pub first: receipts::Number,
    /// The second run's number of the same name; `None` when it printed none.
    pub second: Option<receipts::Number>,
}
