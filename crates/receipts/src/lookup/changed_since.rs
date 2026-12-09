use crate::cover::{file_digests, CoverEntry, CoverRules};
use crate::receipt::Receipt;

use super::{changed_since_digests, FileChange};

/// The covered files that differ from the receipt's record of them, sorted by path: added, removed or modified.
/// `changed_since_digests` over the entries' `file_digests`, so what it never reports, this never reports.
/// `receipt` must carry its covered files (a whole receipt, or one built from `receipt_files`): a receipt from the
/// store's index or a `ReceiptHead` has none, and every covered file would read as added.
pub fn changed_since(receipt: &Receipt, entries: &[CoverEntry], rules: &CoverRules) -> Vec<FileChange> {
    changed_since_digests(receipt, &file_digests(entries, rules), rules)
}
