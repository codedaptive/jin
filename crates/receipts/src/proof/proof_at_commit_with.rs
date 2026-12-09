use std::path::Path;

use checks::Check;

use super::{read_commit, CheckProof, CheckRead, CommitProof, NarrowedProof, ProofError};
use crate::lookup::{check_rules_of, standing_for_key, whole_check_receipt, CheckRules, Narrowing, Standing};
use crate::receipt::{shared_scope, StoredReceipt};

/// What commit `rev` proves under the caller's `narrowing` (spec s12), from the commit alone (`read_commit`). Each
/// sound check stands on its key among the commit's own receipts of it (`standing_for_key`), each with the scope its
/// own text gives (`shared_scope`): a check naming platforms needs a proof from each (spec s12); `--here` counts
/// receipts made on this platform only with these tool versions (another platform the check names counts as
/// recorded), and a `fresh` check's receipt counts only when `--max-age` covers its age (spec s12); a reach receipt
/// counts only when `narrowing.reach_ok` admits it, and an only receipt never counts (spec s13); a platform whose
/// newest attempt `admits_where_made` refuses is absent, and its older receipts are not reached: on this machine's
/// platform, one not validly build-signed, not of `narrowing.build` when set, or under `here` made with other tool
/// versions; another named platform's under `here` only when it, or a reach receipt's base, is not validly signed. A
/// check's `receipt` in the proof is the receipt the whole check stands on (`whole_check_receipt`), in its order:
/// under `here`, the latest-started `failed` among this platform's receipt and each other named platform's newest
/// attempt that takes part; else, where flaky does not count, the latest-started `flaky`; else this platform's
/// receipt, unless it is a pass while a named platform is owed; else none. Its standing's answer stays this
/// platform's.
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
            let rules = check_rules_of(&check.check);
            let standing = check_standing(&check, &rules, narrowing);
            let receipt = whole_check_receipt(&standing, &rules, narrowing).map(|stood| stood.receipt.clone());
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

/// Where one check stands under its `rules` among the commit's receipts of it, every one of them held in the directory.
fn check_standing(check: &CheckRead, rules: &CheckRules, narrowing: &Narrowing) -> Standing {
    let stored: Vec<StoredReceipt> = check
        .receipts
        .iter()
        .map(|read| StoredReceipt {
            receipt: read.receipt.clone(),
            scope: shared_scope(&read.receipt),
            in_directory: true,
        })
        .collect();
    standing_for_key(&stored, &check.key, rules, narrowing)
}
