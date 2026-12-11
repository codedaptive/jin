use std::path::Path;

use checks::Check;

use super::{read_commit, CheckProof, CheckRead, CommitProof, LocalProof, ProofError};
use crate::lookup::{check_rules_of, replaced_ids, standing_for_key, whole_check_receipt, Narrowing, Standing};
use crate::receipt::{key_of, shared_scope, StoredReceipt};
use crate::store::{kept_as_shared, Store};

pub fn proof_at_commit_local(
    repo: &Path,
    rev: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
    narrowing: &Narrowing,
    store: &Store,
) -> Result<LocalProof, ProofError> {
    let read = read_commit(repo, rev, pinning)?;
    let mut local = Vec::with_capacity(read.checks.len());
    let (checks, standings): (Vec<CheckProof>, Vec<Standing>) = read
        .checks
        .into_iter()
        .map(|check| {
            let rules = check_rules_of(&check.check);
            let standing = standing_for_key(&candidates(&check, store), &check.key, &rules, narrowing);
            let stood = whole_check_receipt(&standing, &rules, narrowing);
            local.push(stood.is_some_and(|stood| !stood.in_directory));
            let receipt = stood.map(|stood| stood.receipt.clone());
            (CheckProof { check: check.check.id, key: check.key, receipt }, standing)
        })
        .unzip();
    let proof = CommitProof {
        commit: read.commit,
        has_check_file: read.has_check_file,
        checks,
        problems: read.problems,
        refused: read.refused,
    };
    Ok(LocalProof { proof, standings, local })
}

fn candidates(check: &CheckRead, store: &Store) -> Vec<StoredReceipt> {
    let committed = check.receipts.iter().map(|read| {
        let stored = StoredReceipt { receipt: read.receipt.clone(), scope: shared_scope(&read.receipt), in_directory: true };
        (stored, true, read.replaces.clone())
    });
    let kept = store
        .receipts(&check.check.id)
        .into_iter()
        .filter(|stored| {
            !stored.in_directory
                && key_of(&stored.receipt) == check.key
                && !check.receipts.iter().any(|read| read.receipt.id == stored.receipt.id)
        })
        .map(|stored| {
            let names = kept_as_shared(&stored);
            let replaces = store.replaces_named(&stored.receipt.id);
            (stored, names, replaces)
        });
    let all: Vec<(StoredReceipt, bool, Vec<String>)> = committed.chain(kept).collect();
    let replaced = replaced_ids(all.iter().map(|(stored, names, replaces)| (&stored.receipt, *names, replaces.as_slice())));
    all.into_iter().map(|(stored, _, _)| stored).filter(|stored| !replaced.contains(&stored.receipt.id)).collect()
}
