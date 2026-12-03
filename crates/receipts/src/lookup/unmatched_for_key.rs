use crate::key::ReceiptKey;
use crate::platform::{mismatch_of, Here, Mismatch};
use crate::receipt::StoredReceipt;

use super::{counts_for_key, started_order, Answer};

/// Why nothing answers `key` under `here`, for the reply of `ccjin run`, `status` or `show <check>` (spec s8): among
/// the whole-run receipts of `key` (`counts_for_key`: any verdict but `not available`), the newest on `here`'s
/// platform with what keeps it from answering (`mismatch_of`); with none on that platform, the newest from any other
/// platform with its platform mismatch. `None` when there is no such receipt, or when the newest on `here`'s platform
/// matches, since then the platform and tools are not why nothing answers. The build and signature are the caller's
/// to narrow: it passes candidates as for `--anywhere` (`narrowed_candidates` with `here` `None` and its own build).
pub fn unmatched_for_key(candidates: &[StoredReceipt], key: &ReceiptKey, here: &Here) -> Option<(Answer, Mismatch)> {
    let newest = |on_here: bool| {
        candidates
            .iter()
            .filter(|stored| counts_for_key(stored, key) && (stored.receipt.platform == here.platform) == on_here)
            .max_by(|a, b| started_order(a, b))
    };
    let stored = newest(true).or_else(|| newest(false))?;
    let mismatch = mismatch_of(&stored.receipt, here)?;
    Some((Answer { receipt: stored.receipt.clone(), in_directory: stored.in_directory }, mismatch))
}
