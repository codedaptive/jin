use crate::receipt::StoredReceipt;

use super::{narrowing_admits, Narrowing};

/// The candidates `narrowing`'s build and signature rules admit (`narrowing_admits`), cloned, in their order. A
/// caller applies it before a lookup that takes no narrowing (`answer_on_platform`, `newest_counting`,
/// `dispute_for_check`, `reach_answer`), so a refused receipt counts as absent there too.
pub fn narrowed_candidates(candidates: &[StoredReceipt], narrowing: &Narrowing) -> Vec<StoredReceipt> {
    candidates.iter().filter(|stored| narrowing_admits(&stored.receipt, narrowing)).cloned().collect()
}
