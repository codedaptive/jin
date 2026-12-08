use std::{fs, path::PathBuf};

use receipts::{open_store, proof_at_commit, seal_receipt_built, ReceiptFileError, RunScope, Verdict};
use serde_json::json;
use tempfile::tempdir;

use crate::git_support::{check, commit, git, init, key, matching, write, CHECK};
use crate::store::publish_fixture;

#[test]
fn an_unreadable_receipt_blob_is_refused_by_path_and_the_rest_are_read() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    init(repo);
    let c = check(CHECK);
    let (plain, names) = matching(&key(repo, &c), &c, 100);
    let sealed = seal_receipt_built(plain.receipt, "build-one");
    let mut store = open_store(repo).unwrap();
    let (sealed, _) = publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"", &json!({})).unwrap();
    drop(store);
    write(repo, "validation/jin/unit/notreceipt.json", "not json");
    write(repo, "validation/jin/unit/gone.json", "unique missing receipt blob");
    commit(repo, "receipts");
    let blob = git(repo, &["rev-parse", "HEAD:validation/jin/unit/gone.json"]);
    fs::remove_file(repo.join(".git/objects").join(&blob[..2]).join(&blob[2..])).unwrap();

    let proof = proof_at_commit(repo, "HEAD", &|_| vec![]).unwrap();
    assert_eq!(proof.checks.len(), 1);
    assert_eq!(proof.checks[0].check, "unit");
    let receipt = proof.checks[0].receipt.as_ref().unwrap();
    assert_eq!(receipt.id, sealed.receipt.id);
    assert_eq!(receipt.outcome.verdict, Verdict::Proven);
    assert_eq!(proof.refused.len(), 2);
    assert!(proof.refused.iter().any(|e| matches!(e, ReceiptFileError::Io { path, error }
        if path == &PathBuf::from("validation/jin/unit/gone.json") && !error.is_empty())));
    assert!(proof.refused.iter().any(|e| matches!(e, ReceiptFileError::NotJson { path }
        if path == &PathBuf::from("validation/jin/unit/notreceipt.json"))));
}
