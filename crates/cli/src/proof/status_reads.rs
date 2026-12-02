//! status_reads: what `check_status` asks its caller to read for it (spec s8).
//! No sibling test: it only declares a plain struct.
use checks::Check;
use receipts::Dispute;
use runners::CoveredCode;

/// The reads `check_status` needs beyond the receipts and the hash it is given, so it reads nothing from the disk
/// itself.
pub struct StatusReads<'a> {
    /// The tests a dispute is about: those that both passed and failed among its receipts.
    pub disputed_tests: &'a dyn Fn(&Dispute) -> Vec<String>,
    /// The check's covered code (every entry of the folder plus the check's hash) from the answer's one folder read.
    /// `check_status` calls it only for a check whose receipt is on other covered code than the check's hash, to name what changed.
    pub covered_code: &'a dyn Fn(&Check) -> Result<CoveredCode, String>,
}
