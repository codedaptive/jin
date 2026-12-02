use std::path::Path;

use checks::Check;

use super::{read_commit, CheckProof, CheckRead, CommitProof, NarrowedProof, ProofError};
use crate::lookup::{check_rules_of, standing_for_key, Narrowing, Standing};
use crate::receipt::{shared_scope, StoredReceipt};

/// What commit `rev` proves under the caller's `narrowing` (spec s12), from the commit alone (`read_commit`). Each
/// sound check stands on its key among the commit's own receipts of it (`standing_for_key`), each with the scope its
/// own text gives (`shared_scope`): a check naming platforms needs a proof from each (spec s12); `--here` counts only
/// receipts made on this platform with these tool versions, and a `fresh` check's receipt counts only when
/// `--max-age` covers its age (spec s12); a reach receipt counts only when `narrowing.reach_ok` admits it, and an only
/// receipt never counts (spec s13);
/// a platform whose newest attempt `narrowing_admits` refuses (not validly build-signed, or not of `narrowing.build`
/// when set) is absent, and its older receipts are not reached. A check's `receipt` in the proof is its standing
/// receipt when that counts, else `None`.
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
            let standing = check_standing(&check, narrowing);
            let receipt =
                standing.receipt.as_ref().filter(|_| standing.counts).map(|stood| stood.receipt.clone());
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

/// Where one check stands among the commit's receipts of it, every one of them held in the directory.
fn check_standing(check: &CheckRead, narrowing: &Narrowing) -> Standing {
    let stored: Vec<StoredReceipt> = check
        .receipts
        .iter()
        .map(|read| StoredReceipt { receipt: read.receipt.clone(), scope: shared_scope(&read.receipt), in_directory: true })
        .collect();
    standing_for_key(&stored, &check.key, &check_rules_of(&check.check), narrowing)
}
