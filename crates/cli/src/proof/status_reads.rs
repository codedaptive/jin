//! status_reads: what `check_status` asks its caller to read for it (spec s8).
//! No sibling test: it only declares a plain struct.
use std::path::Path;

use checks::Check;
use receipts::{CoverEntry, Dispute, StoredReceipt};

use super::ReceiptFilesRead;

/// The reads `check_status` needs beyond the receipts and the hash it is given, so it reads nothing from the disk
/// itself but a package's manifest whose entry holds only its git id, under `top` (`cover_refs_at`).
pub struct StatusReads<'a> {
    /// The repository's top folder, under which `cover_refs_at` reads a package's manifests.
    pub top: &'a Path,
    /// The tests a dispute is about: those that both passed and failed among its receipts.
    pub disputed_tests: &'a dyn Fn(&Dispute) -> Vec<String>,
    /// Every entry of the answer's one folder read, the read's own entries lent as they are; or why the folder could
    /// not be read. `check_status` calls it only for a check whose receipt is on other covered code than the check's
    /// hash, to name what changed.
    pub entries: &'a dyn Fn() -> Result<&'a [CoverEntry], String>,
    /// The covered files a stored receipt's file records. `check_status` calls it only for a receipt on other covered
    /// code than the check's hash, once the cover's digests agree, to name what changed.
    pub files: &'a ReceiptFilesRead<'a>,
    /// The digest of one entry (`receipts::entry_digest`). Every digest status makes goes through it.
    pub digest: &'a dyn Fn(&CoverEntry) -> String,
    /// The check's receipts from any platform and tools, narrowed as for `--anywhere`. `check_status` calls it only
    /// when no candidate is left and the narrowing has a `here`, to name the platform or the tool that differs.
    pub anywhere: &'a dyn Fn(&Check) -> Vec<StoredReceipt>,
}
