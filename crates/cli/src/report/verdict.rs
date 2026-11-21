//! Verdict: what one check's answer is.

/// The verdict a receipt holds (spec s9), or `Unproven` when no receipt answers the check (`tn status`,
/// `tn proven`). The default is `Unproven`: a check with no answer is never taken as proven.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Verdict {
    Receipt(receipts::Verdict),
    #[default]
    Unproven,
}
