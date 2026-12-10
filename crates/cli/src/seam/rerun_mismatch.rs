//! rerun_mismatch: what made a run of a check that a receipt would otherwise have answered (spec s16).
use receipts::{Mismatch, Narrowing, ReceiptKey, StoredReceipt};

/// Why the newest receipt of `key` among `all` (a check's receipts in the store) did not answer on this machine: it
/// was made on another platform or with other tool versions (`receipts::unmatched_for_key` over the validly signed
/// ones, any build, `narrowed_candidates` with the default narrowing, as `shown_for_key` asks). `None` under
/// `--anywhere` (`narrowing.here` None), when no receipt of `key` counts, or when the newest on this platform matches.
pub(crate) fn rerun_mismatch(all: &[StoredReceipt], key: &ReceiptKey, narrowing: &Narrowing) -> Option<Mismatch> {
    let here = narrowing.here.as_ref()?;
    let candidates = receipts::narrowed_candidates(all, &Narrowing::default());
    receipts::unmatched_for_key(&candidates, key, here).map(|(_, mismatch)| mismatch)
}
