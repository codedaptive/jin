use std::path::Path;

use checks::Check;

use super::{read_commit, CheckProof, CommitProof, NarrowedProof, ProofError};
use crate::lookup::{check_rules_of, standing_for_key, Narrowing};
use crate::receipt::{RunScope, StoredReceipt};

/// What commit `rev` proves under the caller's `narrowing` (spec s12), from the commit alone (`read_commit`). Each
/// sound check stands on its key among the commit's own receipts of it (`standing_for_key`): a check naming
/// platforms needs a proof from each (l.348); `--here` counts only receipts made on this platform with these tool
/// versions, and a `fresh` check's receipt counts only when `--max-age` covers its age (l.361-363). A check's
/// `receipt` in the proof is its standing receipt when that counts, else `None`.
pub fn proof_at_commit_with(
    repo: &Path,
    rev: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
    narrowing: &Narrowing,
) -> Result<NarrowedProof, ProofError> {
    let read = read_commit(repo, rev, pinning)?;
    let (checks, standings) = read
        .checks
        .into_iter()
        .map(|check| {
            let stored: Vec<StoredReceipt> = check
                .receipts
                .into_iter()
                .map(|receipt| StoredReceipt { receipt, scope: RunScope::Whole, in_directory: true })
                .collect();
            let standing = standing_for_key(&stored, &check.key, &check_rules_of(&check.check), narrowing);
            let receipt = standing.receipt.as_ref().filter(|_| standing.counts).map(|stood| stood.receipt.clone());
            (CheckProof { check: check.check.id, key: check.key, receipt }, standing)
        })
        .unzip();
    Ok(NarrowedProof {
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
