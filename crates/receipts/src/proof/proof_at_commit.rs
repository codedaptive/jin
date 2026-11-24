use std::path::Path;

use checks::Check;

use super::{governing_receipt, read_commit, trusted_keys_for, CheckProof, CommitProof, ProofError};
use crate::lookup::{check_rules_of, Narrowing};
use crate::receipt::Receipt;
use crate::signature::{verify_receipt, SignatureStatus};

/// What commit `rev` proves (spec s12), from the commit alone (`read_commit`): each sound check's key over the
/// commit's code, governed by the commit's own receipts of that check under its rules (`governing_receipt`: only a
/// platform the check counts takes part, a check naming platforms needs a proof from each, a dispute is within one
/// platform, a newest `failed` on a counted platform that does not dispute governs before a pass, a `fresh`
/// check is never governed by an old run, and a reach receipt never governs). A check marked `signed` is governed only by its receipts whose `.minisig`
/// in the commit verifies under a key trusted at `main` (spec s7 guard 4); those keys are read once, and only when
/// some check is signed, and keys that cannot be read are `ProofError::Signature`. A package cover that cannot be
/// resolved is a `ProofError::Package` for the whole proof; git failing to read a `Cargo.toml` is
/// `ProofError::Entries`: the proof could not finish.
pub fn proof_at_commit(
    repo: &Path,
    rev: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
) -> Result<CommitProof, ProofError> {
    let read = read_commit(repo, rev, pinning)?;
    let keys = trusted_keys_for(repo, &read, None)?;
    let checks = read
        .checks
        .into_iter()
        .map(|read| {
            let governs: Vec<Receipt> = read
                .receipts
                .into_iter()
                .filter(|receipt| match (&keys, read.check.signed) {
                    (Some(keys), true) => {
                        verify_receipt(keys, &receipt.bytes, receipt.signature.as_deref()) == SignatureStatus::Valid
                    }
                    _ => true,
                })
                .map(|receipt| receipt.receipt)
                .collect();
            let rules = check_rules_of(&read.check);
            CheckProof {
                receipt: governing_receipt(&governs, &read.key, &rules, &Narrowing::default()),
                check: read.check.id,
                key: read.key,
            }
        })
        .collect();
    Ok(CommitProof {
        commit: read.commit,
        has_check_file: read.has_check_file,
        checks,
        problems: read.problems,
        refused: read.refused,
    })
}
