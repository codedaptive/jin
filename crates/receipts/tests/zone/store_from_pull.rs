use std::fs;
use receipts::{answer_on_platform, current_platform, open_store, CheckRules, RunScope};
use serde_json::json;
use tempfile::tempdir;
use crate::git_support::{check, commit, git, init, key, matching, CHECK};
use crate::store::publish_fixture;

#[test]
fn clone_pull_and_store_rebuild_follow_shared_receipts() {
    let dir = tempdir().unwrap(); let a = dir.path().join("a"); init(&a);
    let c = check(CHECK); let k = key(&a, &c);
    let (first, names) = matching(&k, &c, 100);
    let mut store = open_store(&a).unwrap();
    let (first, published) = publish_fixture(&mut store, &first, &names, RunScope::Whole, b"", &json!({})).unwrap();
    assert!(published.shared);
    drop(store); commit(&a, "first receipt");
    let remote = format!("file://{}", a.display());
    git(dir.path(), &["clone", &remote, "b"]);
    let b = dir.path().join("b"); assert!(!b.join(".jin").exists());
    assert_eq!(key(&b, &c), k);
    let store = open_store(&b).unwrap();
    assert_eq!(answer_on_platform(&store.receipts("unit"), &k, &CheckRules::default(), &current_platform()).answer.unwrap().receipt.id, first.receipt.id);
    drop(store);
    let (second, names) = matching(&k, &c, 200);
    let mut store = open_store(&a).unwrap();
    let (second, _) = publish_fixture(&mut store, &second, &names, RunScope::Whole, b"", &json!({})).unwrap();
    drop(store); commit(&a, "second receipt");
    git(&b, &["pull", "--ff-only"]);
    let store = open_store(&b).unwrap();
    assert_eq!(answer_on_platform(&store.receipts("unit"), &k, &CheckRules::default(), &current_platform()).answer.unwrap().receipt.id, second.receipt.id);
    drop(store); fs::remove_dir_all(b.join(".jin")).unwrap();
    let store = open_store(&b).unwrap();
    assert_eq!(answer_on_platform(&store.receipts("unit"), &k, &CheckRules::default(), &current_platform()).answer.unwrap().receipt.id, second.receipt.id);
}
