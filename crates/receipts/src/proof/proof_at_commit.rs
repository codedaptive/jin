use std::path::Path;

use checks::Check;

use super::{governing_receipt, read_commit, CheckProof, CommitProof, ProofError};

/// What commit `rev` proves (spec s12), from the commit alone (`read_commit`): each sound check's key over the
/// commit's code, governed by the commit's own receipts of that check. A package cover that cannot be resolved is a
/// `ProofError::Package` for the whole proof; git failing to read a `Cargo.toml` is `ProofError::Entries`: the
/// proof could not finish.
pub fn proof_at_commit(
    repo: &Path,
    rev: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
) -> Result<CommitProof, ProofError> {
    let read = read_commit(repo, rev, pinning)?;
    let checks = read
        .checks
        .into_iter()
        .map(|read| CheckProof {
            receipt: governing_receipt(&read.receipts, &read.key),
            check: read.check.id,
            key: read.key,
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
