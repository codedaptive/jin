//! Verdict: what one check's answer is.

/// The verdict a receipt holds (spec s9); `Disputed` when the receipts that match the code disagree; or `Unproven`
/// when no receipt answers the check (`ccjin status`, `ccjin proven`). The default is `Unproven`: a check with no
/// answer is never taken as proven.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Verdict {
    Receipt(receipts::Verdict),
    /// The receipts that match this code disagree, one `proven` and one `failed` (spec s9); never a receipt's own
    /// verdict.
    Disputed,
    #[default]
    Unproven,
}
