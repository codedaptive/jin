//! status_reads: what `check_status` asks its caller to read for it (spec s9).
//! No sibling test: it only declares a plain struct.
use receipts::Dispute;

/// The reads `check_status` needs beyond the receipts it is given, so it reads nothing from the disk itself.
pub struct StatusReads<'a> {
    /// The tests a dispute is about: those that both passed and failed among its receipts.
    pub disputed_tests: &'a dyn Fn(&Dispute) -> Vec<String>,
}
