use crate::cover::{file_digests, CoverEntry, CoverRules};
use crate::receipt::Receipt;

use super::{changed_since_digests, FileChange};

/// The covered files that differ from the receipt's record of them, sorted by path: added, removed or modified.
/// `changed_since_digests` over the entries' `file_digests`, so what it never reports, this never reports.
pub fn changed_since(receipt: &Receipt, entries: &[CoverEntry], rules: &CoverRules) -> Vec<FileChange> {
    changed_since_digests(receipt, &file_digests(entries, rules), rules)
}
