//! status_reads: what `check_status` asks its caller to read for it (spec s7, s9).
//! No sibling test: it only declares a plain struct.
use receipts::{Dispute, SignatureStatus, StoredReceipt};

/// The reads `check_status` needs beyond the receipts it is given, so it reads nothing from the disk itself.
pub struct StatusReads<'a> {
    /// The signature status of a receipt, for a check marked `signed`.
    pub signature: &'a dyn Fn(&StoredReceipt) -> SignatureStatus,
    /// The tests a dispute is about: those that both passed and failed among its receipts.
    pub disputed_tests: &'a dyn Fn(&Dispute) -> Vec<String>,
}
