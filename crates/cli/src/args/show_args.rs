//! ShowArgs: `ccjin show`'s options.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// `ccjin show`'s options: the receipt or check it is asked about and how it answers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShowArgs {
    /// A receipt id or a check id, as written on the line, passed through unchanged; the receipts crate checks a
    /// receipt id's form.
    pub target: String,
    /// Print the whole log this machine kept for the receipt: text in place of the facts, JSON beside them.
    pub log: bool,
    /// Answer in JSON.
    pub json: bool,
    /// List the names of the receipt's tests, where its test list is here.
    pub tests: bool,
    /// `--anywhere`: given a check, a receipt from any platform and tool versions may answer.
    pub anywhere: bool,
}
