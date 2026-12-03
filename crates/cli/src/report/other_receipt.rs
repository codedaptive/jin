//! OtherReceipt: another named platform's newest receipt, shown beside this machine's answer (spec s8).
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// The platform, the verdict and the id of the newest receipt of one other platform a check names.
#[derive(Debug, Clone, PartialEq)]
pub struct OtherReceipt {
    pub platform: String,
    pub verdict: receipts::Verdict,
    pub receipt: String,
}
