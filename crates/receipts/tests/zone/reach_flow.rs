use std::{fs, time::Duration};

use receipts::{
    answer_on_platform, base_receipt_at, current_platform, open_store, proof_at_commit_with,
    reach_answer, seal_receipt_built, standing_for_key, CheckRules, Narrowing, Reach, RunScope,
};
use serde_json::json;
use tempfile::tempdir;

use crate::git_support::{check, commit, git, init, key, matching, write, CHECK};
use crate::store::publish_fixture;

const BUILD: &str = "build-one";

#[test]
fn reach_flow_from_base_to_proof_and_write_back() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    init(repo);
    let check = check(CHECK);
    let base_key = key(repo, &check);
    let (whole, names) = matching(&base_key, &check, 100);
    let mut whole_receipt = whole.receipt;
    whole_receipt.platform = current_platform();
    let whole = seal_receipt_built(whole_receipt, BUILD);
    let mut store = open_store(repo).unwrap();
    let (whole, published) = publish_fixture(&mut store, &whole, &names, RunScope::Whole, b"", &json!({})).unwrap();
    assert!(published.shared);
    drop(store);
    commit(repo, "whole proof");
    let base_sha = git(repo, &["rev-parse", "HEAD"]);
    let reach = base_receipt_at(repo, "HEAD", &check, &base_key.definition, &|_| vec![])
        .unwrap().unwrap();
    assert_eq!(reach.base, base_sha);
    assert_eq!(reach.base_receipt["id"], whole.receipt.id);

    write(repo, "src/main.txt", "changed covered code\n");
    commit(repo, "covered change");
    let new_key = key(repo, &check);
    let (candidate, names) = matching(&new_key, &check, 200);
    let mut receipt = candidate.receipt;
    receipt.platform = current_platform();
    receipt.selection = "reach".into();
    receipt.reach = Some(Reach { tests: vec!["tests/unit.rs".into()], ..reach });
    let sealed = seal_receipt_built(receipt, BUILD);
    let results = json!([{ "name": names[0] }, { "name": names[1] }]);
    let rules = CheckRules::default();
    let mut store = open_store(repo).unwrap();
    let (sealed, published) = publish_fixture(&mut store, &sealed, &names, RunScope::Reach, b"", &results).unwrap();
    assert!(published.shared);
    let id = &sealed.receipt.id;
    let directory_file = repo.join(format!("validation/jin/unit/{id}.json"));
    let store_file = repo.join(format!(".jin/receipts/unit/{id}.json"));
    assert_eq!(fs::read(&directory_file).unwrap(), sealed.text.as_bytes());
    assert_eq!(fs::read(&store_file).unwrap(), sealed.text.as_bytes());
    assert!(answer_on_platform(&store.receipts("unit"), &new_key, &rules, &current_platform()).answer.is_none());
    drop(store);

    fs::remove_dir_all(repo.join(".jin")).unwrap();
    let mut store = open_store(repo).unwrap();
    let candidates = store.receipts("unit");
    assert!(answer_on_platform(&candidates, &new_key, &rules, &current_platform()).answer.is_none());
    assert_eq!(reach_answer(&candidates, &new_key, &rules, &base_sha).unwrap().receipt.id, *id);
    assert!(reach_answer(&candidates, &new_key, &rules, "another-base").is_none());
    for (reach_ok, expected) in [(false, None), (true, Some(id.as_str()))] {
        let narrowing = Narrowing { reach_ok, now_ms: 300, ..Default::default() };
        let standing = standing_for_key(&candidates, &new_key, &rules, &narrowing);
        assert_eq!(standing.answer.as_ref().map(|answer| answer.receipt.id.as_str()), expected, "reach_ok={reach_ok}");
    }

    // Recreate the local copy and its results after exercising a directory-only rebuild.
    publish_fixture(&mut store, &sealed, &names, RunScope::Reach, b"", &results).unwrap();
    drop(store);
    commit(repo, "reach proof");
    for (reach_ok, expected) in [(false, None), (true, Some(id.as_str()))] {
        let narrowing = Narrowing { reach_ok, now_ms: 300, ..Default::default() };
        let proof = proof_at_commit_with(repo, "HEAD", &|_| vec![], &narrowing).unwrap();
        assert_eq!(proof.proof.checks.len(), 1);
        assert_eq!(proof.proof.checks[0].receipt.as_ref().map(|receipt| receipt.id.as_str()), expected, "reach_ok={reach_ok}");
    }

    fs::remove_file(&directory_file).unwrap();
    let mut store = open_store(repo).unwrap();
    let interval = Duration::from_millis(10);
    assert!(!store.write_back_locked(id, interval, &mut |_| {}).unwrap());
    assert!(!directory_file.exists());
    assert!(store.write_back_reach_locked(id, &base_sha, &new_key, interval, &mut |_| {}).unwrap());
    assert_eq!(fs::read(directory_file).unwrap(), sealed.text.as_bytes());
}
