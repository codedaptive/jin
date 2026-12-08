use std::fs;
use receipts::{open_store, proof_at_commit, seal_receipt_built, ProofError, ReceiptFileError, RunScope, Verdict};
use serde_json::json;
use tempfile::tempdir;
use crate::git_support::{check, commit, git, init, key, matching, write, CHECK};
use crate::store::publish_fixture;

#[test]
fn committed_proof_travels_to_clone_and_survives_rebase_but_not_covered_edit() {
    let dir = tempdir().unwrap(); let repo = dir.path().join("repo"); init(&repo);
    git(&repo, &["checkout", "-b", "feature"]);
    let c = check(CHECK); let k = key(&repo, &c); let (plain, names) = matching(&k, &c, 100);
    let sealed = seal_receipt_built(plain.receipt, "build-one");
    let mut store = open_store(&repo).unwrap();
    let (sealed, _) = publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"", &json!({})).unwrap();
    drop(store); commit(&repo, "proof");
    let proof = proof_at_commit(&repo, "HEAD", &|_| vec![]).unwrap();
    assert!(proof.has_check_file); assert!(proof.problems.is_empty()); assert!(proof.refused.is_empty());
    assert_eq!(proof.checks.len(), 1);
    let r = proof.checks[0].receipt.as_ref().unwrap();
    assert_eq!(r.id, sealed.receipt.id); assert_eq!(r.outcome.verdict, Verdict::Proven);
    git(dir.path(), &["clone", repo.to_str().unwrap(), "clone"]);
    let clone = dir.path().join("clone"); assert!(!clone.join(".jin").exists());
    let cloned = proof_at_commit(&clone, "HEAD", &|_| vec![]).unwrap();
    assert_eq!(cloned.checks, proof.checks); assert!(!clone.join(".jin").exists());
    git(&repo, &["checkout", "main"]);
    write(&repo, "other/outside.txt", "new base\n"); commit(&repo, "outside change");
    git(&repo, &["checkout", "feature"]); git(&repo, &["rebase", "main"]);
    let rebased = proof_at_commit(&repo, "HEAD", &|_| vec![]).unwrap();
    assert_ne!(rebased.commit, proof.commit);
    assert_eq!(rebased.checks[0].receipt.as_ref().unwrap().id, sealed.receipt.id);
    assert_eq!(rebased.checks[0].receipt.as_ref().unwrap().outcome.verdict, Verdict::Proven);
    write(&repo, "src/main.txt", "changed covered code\n"); commit(&repo, "covered change");
    assert!(proof_at_commit(&repo, "HEAD", &|_| vec![]).unwrap().checks[0].receipt.is_none());
}

#[test]
fn commit_without_check_file_reports_none() {
    let dir = tempdir().unwrap(); init(dir.path());
    fs::remove_file(dir.path().join("jin.toml")).unwrap(); commit(dir.path(), "remove check file");
    let proof = proof_at_commit(dir.path(), "HEAD", &|_| vec![]).unwrap();
    assert!(!proof.has_check_file); assert!(proof.checks.is_empty());
}

#[test]
fn unknown_revision_is_no_such_commit() {
    let dir = tempdir().unwrap(); init(dir.path());
    assert!(matches!(proof_at_commit(dir.path(), "not-a-real-revision", &|_| vec![]), Err(ProofError::NoSuchCommit(rev)) if rev == "not-a-real-revision"));
}

#[test]
fn mismatched_receipt_name_is_refused_and_never_proves() {
    let dir = tempdir().unwrap(); init(dir.path());
    let c = check(CHECK); let k = key(dir.path(), &c); let (sealed, _) = matching(&k, &c, 100);
    write(dir.path(), "validation/jin/unit/wrong.json", &sealed.text); commit(dir.path(), "wrong receipt name");
    let proof = proof_at_commit(dir.path(), "HEAD", &|_| vec![]).unwrap();
    assert_eq!(proof.checks.len(), 1); assert!(proof.checks[0].receipt.is_none());
    assert!(proof.refused.iter().any(|e| matches!(e, ReceiptFileError::NameMismatch { path, .. } if path.ends_with("validation/jin/unit/wrong.json"))));
}
