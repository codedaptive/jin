//! Shown: what `tn show` answers about one receipt.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// One receipt found by its id, where it was found, and its log when asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub receipt: receipts::Receipt,
    /// The receipt is in validation/tensile/, shared with everyone who has the repository; false when it is in
    /// this machine's store alone.
    pub shared: bool,
    /// The whole log this machine kept for the receipt: `Some` only when it was asked for and is kept here, since
    /// logs stay on the machine that ran the check.
    pub log: Option<Vec<u8>>,
}
