use crate::key::ReceiptKey;
use crate::receipt::{verdict_answers, StoredReceipt};

use super::{counts_for_key, dispute_among, narrowing_admits, started_order, Narrowing};

/// The receipts of `platform` in the directory that an agreeing newer one of the same platform makes redundant for
/// `key` (spec s7: a whole run replaces only its own platform's receipt; another platform's receipt is never
/// deleted).
///
/// Only directory receipts made on `platform` that count for `key`, whose verdict answers and whose build signature
/// checks (`narrowing_admits` under the default narrowing) take part. A receipt whose signature does not check is
/// absent: it is not kept, makes nothing redundant, has no part in the dispute and is never returned. When they
/// hold both a `proven` and a `failed` one they dispute (`dispute_among`) and none is returned. Otherwise the newest
/// is kept and every older one, which shares its verdict, is returned, oldest first. Receipts of other platforms are
/// never returned.
pub(crate) fn agreeing_older<'a>(
    candidates: &'a [StoredReceipt],
    key: &ReceiptKey,
    platform: &str,
) -> Vec<&'a StoredReceipt> {
    let mut answering: Vec<&StoredReceipt> = candidates
        .iter()
        .filter(|stored| {
            stored.in_directory
                && stored.receipt.platform == platform
                && counts_for_key(stored, key)
                && verdict_answers(stored.receipt.outcome.verdict)
                && narrowing_admits(&stored.receipt, &Narrowing::default())
        })
        .collect();
    if dispute_among(answering.iter().copied()).is_some() {
        return Vec::new();
    }
    answering.sort_by(|a, b| started_order(a, b));
    answering.pop();
    answering
}
