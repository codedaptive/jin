//! Shown: what `tn show` answers about one receipt.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// One receipt found by its id or for a check, where it was found, and its log or its test names when asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub receipt: receipts::Receipt,
    /// The receipt is in validation/tensile/, shared with everyone who has the repository; false when it is in
    /// this machine's store alone.
    pub shared: bool,
    /// The whole log this machine kept for the receipt: `Some` only when it was asked for and is kept here, since
    /// logs stay on the machine that ran the check.
    pub log: Option<Vec<u8>>,
    /// The names of the receipt's tests, one per test the tool reports: `Some` only when they were asked for and
    /// are here, in the receipt's test list in validation/tensile/ or in the run's results in this machine's store.
    pub tests: Option<Vec<String>>,
    /// The receipt was found for a check on its code here, not by its id.
    pub for_check: bool,
    /// Found for a check, and the receipts that count for that code disagree, so the receipt shown answers nothing.
    pub disputed: bool,
    /// Found for a check, the named platforms with no proof of their own, in the order named; empty otherwise.
    pub owed: Vec<String>,
    /// Found for a fresh check: how long before the question its newest receipt on this code started, in ms. That
    /// receipt is a record, not an answer. `None` otherwise.
    pub fresh_age_ms: Option<u64>,
}
