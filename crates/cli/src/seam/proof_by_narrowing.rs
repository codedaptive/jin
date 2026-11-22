//! proof_by_narrowing: each check of a `tn proven --here` call, taken from the proof read under its own narrowing.
use receipts::{Narrowing, SignedProof};

/// `base`, the proof read under `plain`, with each check named in a group of `reads` (a narrowing, the ids of the
/// checks asked under it, and the proof read under it) given its CheckProof and SignedStanding, signature included,
/// from its own group's read, matched by id. Returns the proof in `base`'s check order and the narrowing each check was asked under
/// (`narrowings[i]` for `proof.checks[i]`); a check in no group keeps its read under `plain`.
pub(crate) fn proof_by_narrowing(
    mut base: SignedProof,
    plain: &Narrowing,
    reads: Vec<(Narrowing, Vec<String>, SignedProof)>,
) -> (SignedProof, Vec<Narrowing>) {
    let mut narrowings = vec![plain.clone(); base.proof.checks.len()];
    for (narrowing, ids, read) in reads {
        for (check, standing) in read.proof.checks.into_iter().zip(read.standings) {
            let at = base.proof.checks.iter().position(|mine| mine.check == check.check);
            if let Some(at) = at.filter(|_| ids.contains(&check.check)) {
                (base.proof.checks[at], base.standings[at], narrowings[at]) = (check, standing, narrowing.clone());
            }
        }
    }
    (base, narrowings)
}
