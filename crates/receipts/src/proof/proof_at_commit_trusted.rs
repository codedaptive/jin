use std::path::Path;

use checks::Check;

use super::{read_commit, trusted_keys_for, CheckProof, CheckRead, CommitProof, ProofError, SignedProof};
use crate::lookup::{check_rules_of, signed_standing_for_key, Narrowing, SignedStanding};
use crate::receipt::{shared_scope, StoredReceipt};
use crate::signature::{verify_receipt, SignatureStatus, TrustedKeys};

/// What commit `rev` proves under the caller's `narrowing` (spec s12) and the keys trusted at `trust` (spec s7 guard
/// 4; `main` when `None`), from the commit alone (`read_commit`). Each sound check stands on its key among the
/// commit's own receipts of it (`signed_standing_for_key`), each with the scope its own text gives (`shared_scope`):
/// a check naming platforms needs a proof from each; `--here` counts only receipts made on this platform with these
/// tool versions, a `fresh` check's receipt counts only when `--max-age` covers its age (spec s12), and a reach
/// receipt counts only when `narrowing.reach_ok` admits it through the standing (spec s13); under
/// `narrowing.require_signature` a receipt without a valid build signature counts as absent, and `narrowing.build`
/// keeps only that build's validly signed receipts (`narrowing_admits`). A check marked `signed` counts only receipts whose `.minisig`
/// in the commit verifies over the receipt's bytes under a trusted key. A check's `receipt` in the proof is its
/// standing receipt when that counts, else `None`.
///
/// The trusted keys are read once, and only when some check is signed; then each standing carries its receipt's
/// signature status. With no check signed no keys are read, and every standing's `signature` is `None`. Keys that
/// cannot be read are `ProofError::Signature`.
pub fn proof_at_commit_trusted(
    repo: &Path,
    rev: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
    narrowing: &Narrowing,
    trust: Option<&str>,
) -> Result<SignedProof, ProofError> {
    let read = read_commit(repo, rev, pinning)?;
    let keys = trusted_keys_for(repo, &read, trust)?;
    let (checks, standings) = read
        .checks
        .into_iter()
        .map(|check| {
            let signed = check_standing(&check, narrowing, keys.as_ref());
            let receipt = signed
                .standing
                .receipt
                .as_ref()
                .filter(|_| signed.standing.counts)
                .map(|stood| stood.receipt.clone());
            (CheckProof { check: check.check.id, key: check.key, receipt }, signed)
        })
        .unzip();
    Ok(SignedProof {
        proof: CommitProof {
            commit: read.commit,
            has_check_file: read.has_check_file,
            checks,
            problems: read.problems,
            refused: read.refused,
        },
        standings,
    })
}

/// Where one check stands, with its standing receipt's signature under `keys`; `None` keys: no signature status.
fn check_standing(check: &CheckRead, narrowing: &Narrowing, keys: Option<&TrustedKeys>) -> SignedStanding {
    let stored: Vec<StoredReceipt> = check
        .receipts
        .iter()
        .map(|read| StoredReceipt { receipt: read.receipt.clone(), scope: shared_scope(&read.receipt), in_directory: true })
        .collect();
    // Every candidate is in the directory, so its id alone finds the bytes it was read from.
    let status = |stored: &StoredReceipt| {
        let found = check.receipts.iter().find(|read| read.receipt.id == stored.receipt.id);
        match (keys, found) {
            (Some(keys), Some(read)) => verify_receipt(keys, &read.bytes, read.signature.as_deref()),
            // Only with no keys read, when no check is signed; the status is dropped below.
            _ => SignatureStatus::Unsigned,
        }
    };
    let rules = check_rules_of(&check.check);
    let signed = signed_standing_for_key(&stored, &check.key, &rules, narrowing, &status, check.check.signed);
    SignedStanding { signature: signed.signature.filter(|_| keys.is_some()), ..signed }
}
