use crate::key::ReceiptKey;
use crate::receipt::StoredReceipt;
use crate::signature::SignatureStatus;

use super::{standing_for_key, CheckRules, Narrowing, SignedStanding, Standing};

/// Where the check stands on `key` (`standing_for_key`), with the `.minisig` signature of the receipt that stands, as
/// `signature` gives it (spec s7 guard 4).
///
/// Without `require_signed` the standing is `standing_for_key` over every candidate, and `signature` is asked of the
/// standing receipt alone. With it, only the candidates whose signature is `Valid` count at all, so an unsigned, bad
/// or untrusted receipt can neither answer nor dispute. When none of those stands, the receipt that would stand over
/// every candidate is still shown with its age and its signature, so the caller can say why it does not count; it
/// neither counts nor answers.
pub fn signed_standing_for_key(
    candidates: &[StoredReceipt],
    key: &ReceiptKey,
    rules: &CheckRules,
    narrowing: &Narrowing,
    signature: &dyn Fn(&StoredReceipt) -> SignatureStatus,
    require_signed: bool,
) -> SignedStanding {
    // The candidate a standing's receipt was taken from: an id is held once in the directory and once in the store.
    let position = |standing: &Standing| {
        standing.receipt.as_ref().and_then(|stood| {
            candidates
                .iter()
                .position(|stored| stored.receipt.id == stood.receipt.id && stored.in_directory == stood.in_directory)
        })
    };
    let shown = standing_for_key(candidates, key, rules, narrowing);
    if !require_signed {
        let status = position(&shown).map(|at| signature(&candidates[at]));
        return SignedStanding { standing: shown, signature: status };
    }
    let statuses: Vec<SignatureStatus> = candidates.iter().map(signature).collect();
    let valid: Vec<StoredReceipt> = candidates
        .iter()
        .zip(&statuses)
        .filter(|(_, status)| **status == SignatureStatus::Valid)
        .map(|(stored, _)| stored.clone())
        .collect();
    let standing = standing_for_key(&valid, key, rules, narrowing);
    if standing.receipt.is_some() {
        return SignedStanding { standing, signature: Some(SignatureStatus::Valid) };
    }
    SignedStanding {
        signature: position(&shown).map(|at| statuses[at].clone()),
        standing: Standing { receipt: shown.receipt, age_ms: shown.age_ms, ..standing },
    }
}
