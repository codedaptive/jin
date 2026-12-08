use std::{fs, time::Duration};

use receipts::{
    answer_on_platform, current_platform, narrowed_candidates, open_store, proof_at_commit_with,
    read_receipt_file, seal_receipt, seal_receipt_built, signature_valid, standing_for_key,
    CheckRules, LogPart, Narrowing, RunScope,
};
use serde_json::json;
use tempfile::tempdir;

use crate::git_support::{check, commit, init, key, matching, CHECK};
use crate::store::publish_fixture;

const BUILD: &str = "build-one";
const INTERVAL: Duration = Duration::from_millis(10);

#[test]
fn only_validly_signed_receipts_count_in_lookup_and_proof() {
    for (kind, counts) in [("unsigned", false), ("tampered", false), ("signed", true)] {
        let dir = tempdir().unwrap();
        let repo = dir.path();
        init(repo);
        let check = check(CHECK);
        let key = key(repo, &check);
        let (plain, names) = matching(&key, &check, 100);
        let sealed = match kind {
            "unsigned" => plain,
            "signed" => seal_receipt_built(plain.receipt, BUILD),
            "tampered" => {
                let mut receipt = seal_receipt_built(plain.receipt, BUILD).receipt;
                receipt.tests.passed += 1;
                seal_receipt(receipt)
            }
            _ => unreachable!(),
        };
        let mut store = open_store(repo).unwrap();
        let (sealed, published) = publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"", &json!({})).unwrap();
        assert!(published.shared, "{kind}");
        let narrowing = Narrowing { now_ms: 300, ..Default::default() };
        let standing = standing_for_key(&store.receipts("unit"), &key, &CheckRules::default(), &narrowing);
        assert_eq!(standing.answer.as_ref().map(|a| a.receipt.id.as_str()), counts.then_some(sealed.receipt.id.as_str()), "{kind}");
        drop(store);
        commit(repo, "receipt proof");
        let proof = proof_at_commit_with(repo, "HEAD", &|_| vec![], &narrowing).unwrap();
        assert_eq!(proof.proof.checks.len(), 1, "{kind}");
        assert_eq!(proof.proof.checks[0].receipt.as_ref().map(|r| r.id.as_str()), counts.then_some(sealed.receipt.id.as_str()), "{kind}");
    }
}

#[test]
fn build_narrows_answer_and_write_back() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    init(repo);
    let check = check(CHECK);
    let key = key(repo, &check);
    let (plain, names) = matching(&key, &check, 100);
    let sealed = seal_receipt_built(plain.receipt, BUILD);
    let results = json!([{ "name": names[0] }, { "name": names[1] }]);
    let mut store = open_store(repo).unwrap();
    let (sealed, published) = publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"", &results).unwrap();
    assert!(published.shared);
    let id = &sealed.receipt.id;
    let directory_file = repo.join(format!("validation/jin/unit/{id}.json"));
    let wrong = Narrowing { build: Some("other".into()), ..Default::default() };
    let right = Narrowing { build: Some(BUILD.into()), ..Default::default() };
    for (narrowing, expected) in [(&wrong, None), (&right, Some(id.as_str()))] {
        let candidates = narrowed_candidates(&store.receipts("unit"), narrowing);
        let answer = answer_on_platform(&candidates, &key, &CheckRules::default(), &current_platform());
        assert_eq!(answer.answer.as_ref().map(|a| a.receipt.id.as_str()), expected);
    }
    assert!(!store.write_back_narrowed_locked_parallel(id, &wrong, false, INTERVAL, &mut |_| {}).unwrap());
    assert_eq!(fs::read(&directory_file).unwrap(), sealed.text.as_bytes());
    drop(store);
    fs::remove_file(&directory_file).unwrap();
    let mut store = open_store(repo).unwrap();
    assert!(!store.write_back_narrowed_locked_parallel(id, &wrong, false, INTERVAL, &mut |_| {}).unwrap());
    assert!(!directory_file.exists());
    assert!(store.write_back_narrowed_locked_parallel(id, &right, false, INTERVAL, &mut |_| {}).unwrap());
    assert_eq!(fs::read(&directory_file).unwrap(), sealed.text.as_bytes());
}

#[test]
fn built_receipt_round_trips_store_and_directory() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    init(repo);
    let check = check(CHECK);
    let key = key(repo, &check);
    let (plain, names) = matching(&key, &check, 100);
    let sealed = seal_receipt_built(plain.receipt, BUILD);
    let mut store = open_store(repo).unwrap();
    let (sealed, published) = publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"", &json!({})).unwrap();
    assert!(published.shared);
    let id = &sealed.receipt.id;
    let local_file = repo.join(format!(".jin/receipts/unit/{id}.json"));
    let directory_file = repo.join(format!("validation/jin/unit/{id}.json"));
    assert_eq!(fs::read(&local_file).unwrap(), sealed.text.as_bytes());
    assert!(signature_valid(&store.receipt(id).unwrap().receipt));
    assert_eq!(fs::read(&directory_file).unwrap(), sealed.text.as_bytes());
    drop(store);
    let store = open_store(repo).unwrap();
    let candidates = store.receipts("unit");
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].receipt.build.as_deref(), Some(BUILD));
    assert!(signature_valid(&candidates[0].receipt));
    drop(store);
    fs::remove_file(repo.join(".jin/index.json")).unwrap();
    let store = open_store(repo).unwrap();
    let candidates = store.receipts("unit");
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].receipt.build.as_deref(), Some(BUILD));
    assert!(signature_valid(&candidates[0].receipt));
    drop(store);
    fs::remove_dir_all(repo.join(".jin")).unwrap();
    let store = open_store(repo).unwrap();
    let candidates = store.receipts("unit");
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].receipt.id, *id);
    assert!(signature_valid(&candidates[0].receipt));
    let read_back = read_receipt_file(&directory_file).unwrap();
    assert_eq!(read_back.id, *id);
    assert!(signature_valid(&read_back));
    assert_eq!(fs::read(&directory_file).unwrap(), sealed.text.as_bytes());
}

#[test]
fn unsigned_receipt_keeps_id_and_omits_new_members() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    init(repo);
    let check = check(CHECK);
    let key = key(repo, &check);
    let (plain, names) = matching(&key, &check, 100);
    let mut receipt = plain.receipt;
    // The empty log's part (its hash `shasum -a 256` of no bytes), the part `publish_fixture` seals in for its
    // empty log, so publishing keeps the id.
    receipt.log = LogPart { chars: 0, hash: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".into() };
    let sealed = seal_receipt(receipt);
    // Computed outside the code: the first 16 hex of the SHA-256 of this receipt's sorted compact JSON without its id
    // and signature.
    const ID: &str = "a5c8f493845f5821";
    assert_eq!(sealed.receipt.id, ID, "{}", sealed.text);
    let value: serde_json::Value = serde_json::from_str(&sealed.text).unwrap();
    assert!(value.get("build").is_none());
    assert!(value.get("signature").is_none());
    let mut store = open_store(repo).unwrap();
    let (_, published) = publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"", &json!({})).unwrap();
    assert!(published.shared);
    let file = repo.join(format!("validation/jin/unit/{ID}.json"));
    assert_eq!(read_receipt_file(&file).unwrap().id, ID);
}
