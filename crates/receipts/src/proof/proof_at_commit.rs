use std::path::Path;

use checks::Check;

use super::{governing_receipt, read_commit, CheckProof, CommitProof, ProofError};
use crate::lookup::{check_rules_of, Narrowing};
use crate::receipt::Receipt;

/// What commit `rev` proves (spec s12), from the commit alone (`read_commit`): each sound check's key over the
/// commit's code, governed by the commit's own receipts of that check under its rules (`governing_receipt`: only a
/// platform the check counts takes part, a check naming platforms needs a proof from each, a dispute is within one
/// platform, a newest `failed` on a counted platform that does not dispute governs before a pass, a `fresh`
/// check is never governed by an old run, a reach receipt never governs, and neither does a newest attempt without a
/// valid build signature). A package cover that cannot be resolved is a `ProofError::Package` for the whole proof; git
/// failing to read a `Cargo.toml` is `ProofError::Entries`: the proof could not finish. A receipt blob git cannot read
/// does not fail the proof: it is refused, in `refused` as `ReceiptFileError::Io` by its path, beside the files
/// refused for their text.
pub fn proof_at_commit(
    repo: &Path,
    rev: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
) -> Result<CommitProof, ProofError> {
    let read = read_commit(repo, rev, pinning)?;
    let checks = read
        .checks
        .into_iter()
        .map(|read| {
            let governs: Vec<Receipt> = read.receipts.into_iter().map(|receipt| receipt.receipt).collect();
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
