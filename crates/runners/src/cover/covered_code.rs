//! `CoveredCode`: a check's folder as it stood when it was read, and the hash of what the check covers in it.

use receipts::CoverEntry;

/// Every entry of the folder that git sees (tracked, and untracked but not ignored), read from disk at one moment,
/// and the covered-code hash over the entries the check covers (spec s8). A sealed run writes out `entries`.
#[derive(Debug, Clone, PartialEq)]
pub struct CoveredCode {
    /// Every entry git sees, sorted by path; a tracked file deleted from the folder is not one, but a declared
    /// submodule whose folder is absent is, by its pin.
    pub entries: Vec<CoverEntry>,
    /// `receipts::code_hash` over the entries the check covers.
    pub hash: String,
}
