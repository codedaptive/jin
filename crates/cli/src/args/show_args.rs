//! ShowArgs: `tn show`'s options.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// `tn show`'s options: the one receipt it is asked about and how it answers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShowArgs {
    /// The receipt id as written on the line, passed through unchanged; the receipts crate checks its form.
    pub receipt: String,
    /// Print the whole log this machine kept for the receipt: text in place of the facts, JSON beside them.
    pub log: bool,
    /// Answer in JSON.
    pub json: bool,
}
