use std::{fs, time::Duration};

use receipts::{
    answer_on_platform, current_platform, narrowed_candidates, open_store, proof_at_commit_trusted,
    read_receipt_file, seal_receipt, seal_receipt_built, signature_valid, standing_for_key,
    CheckRules, Narrowing, RunScope,
};
use serde_json::json;
use tempfile::tempdir;

use crate::git_support::{check, commit, init, key, matching, CHECK};

const BUILD: &str = "build-one";
const INTERVAL: Duration = Duration::from_millis(10);

#[test]
fn require_signature_in_lookup_and_proof() {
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
        assert!(store.publish(&sealed, &names, RunScope::Whole, b"", &json!({})).unwrap().shared, "{kind}");
        let narrowing = Narrowing { require_signature: true, now_ms: 300, ..Default::default() };
        let standing = standing_for_key(&store.receipts("unit"), &key, &CheckRules::default(), &narrowing);
        assert_eq!(standing.answer.as_ref().map(|a| a.receipt.id.as_str()), counts.then_some(sealed.receipt.id.as_str()), "{kind}");
        drop(store);
        commit(repo, "receipt proof");
        let proof = proof_at_commit_trusted(repo, "HEAD", &|_| vec![], &narrowing, None).unwrap();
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
    let id = &sealed.receipt.id;
    let directory_file = repo.join(format!("validation/tensile/unit/{id}.json"));
    let results = json!([{ "name": names[0] }, { "name": names[1] }]);
    let mut store = open_store(repo).unwrap();
    assert!(store.publish(&sealed, &names, RunScope::Whole, b"", &results).unwrap().shared);
    let wrong = Narrowing { build: Some("other".into()), ..Default::default() };
    let right = Narrowing { build: Some(BUILD.into()), ..Default::default() };
    for (narrowing, expected) in [(&wrong, None), (&right, Some(id.as_str()))] {
        let candidates = narrowed_candidates(&store.receipts("unit"), narrowing);
        let answer = answer_on_platform(&candidates, &key, &CheckRules::default(), &current_platform());
        assert_eq!(answer.answer.as_ref().map(|a| a.receipt.id.as_str()), expected);
    }
    assert!(!store.write_back_narrowed_locked(id, &wrong, INTERVAL, &mut |_| {}).unwrap());
    assert_eq!(fs::read(&directory_file).unwrap(), sealed.text.as_bytes());
    drop(store);
    fs::remove_file(&directory_file).unwrap();
    let mut store = open_store(repo).unwrap();
    assert!(!store.write_back_narrowed_locked(id, &wrong, INTERVAL, &mut |_| {}).unwrap());
    assert!(!directory_file.exists());
    assert!(store.write_back_narrowed_locked(id, &right, INTERVAL, &mut |_| {}).unwrap());
    assert_eq!(fs::read(&directory_file).unwrap(), sealed.text.as_bytes());
}

#[test]
fn default_narrowing_preserves_answers_and_write_back() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    init(repo);
    let check = check(CHECK);
    let key = key(repo, &check);
    let (signed, names) = matching(&key, &check, 200);
    let mut signed = signed.receipt;
    signed.platform = current_platform();
    let signed = seal_receipt_built(signed, BUILD);
    let (unsigned, _) = matching(&key, &check, 100);
    let mut unsigned = unsigned.receipt;
    unsigned.platform = current_platform();
    let unsigned = seal_receipt(unsigned);
    let results = json!([{ "name": names[0] }, { "name": names[1] }]);
    let mut store = open_store(repo).unwrap();
    assert!(store.publish(&unsigned, &names, RunScope::Whole, b"", &results).unwrap().shared);
    assert!(store.publish(&signed, &names, RunScope::Whole, b"", &results).unwrap().shared);
    let narrowing = Narrowing::default();
    let candidates = store.receipts("unit");
    assert_eq!(candidates.len(), 2);
    let standing = standing_for_key(&candidates, &key, &CheckRules::default(), &narrowing);
    assert_eq!(standing.receipt.unwrap().receipt.id, signed.receipt.id);
    assert_eq!(standing.answer.unwrap().receipt.id, signed.receipt.id);
    let narrowed = narrowed_candidates(&candidates, &narrowing);
    assert_eq!(narrowed.len(), 2);
    for choices in [&candidates, &narrowed] {
        let answer = answer_on_platform(choices, &key, &CheckRules::default(), &current_platform());
        assert_eq!(answer.answer.unwrap().receipt.id, signed.receipt.id);
    }
    drop(store);
    commit(repo, "signed and unsigned proofs");
    let proof = proof_at_commit_trusted(repo, "HEAD", &|_| vec![], &narrowing, None).unwrap();
    assert_eq!(proof.proof.checks.len(), 1);
    assert_eq!(proof.proof.checks[0].receipt.as_ref().unwrap().id, signed.receipt.id);

    let directory_file = repo.join(format!("validation/tensile/unit/{}.json", signed.receipt.id));
    fs::remove_file(&directory_file).unwrap();
    let mut store = open_store(repo).unwrap();
    assert!(store.write_back_locked(&signed.receipt.id, INTERVAL, &mut |_| {}).unwrap());
    assert_eq!(fs::read(&directory_file).unwrap(), signed.text.as_bytes());
    drop(store);
    fs::remove_file(&directory_file).unwrap();
    let mut store = open_store(repo).unwrap();
    assert!(store.write_back_narrowed_locked(&signed.receipt.id, &narrowing, INTERVAL, &mut |_| {}).unwrap());
    assert_eq!(fs::read(&directory_file).unwrap(), signed.text.as_bytes());

    let mut newer_unsigned = unsigned.receipt.clone();
    newer_unsigned.time.started_ms = 250;
    let newer_unsigned = seal_receipt(newer_unsigned);
    assert!(store.publish(&newer_unsigned, &names, RunScope::Whole, b"", &results).unwrap().shared);
    let candidates = store.receipts("unit");
    let narrowed = narrowed_candidates(&candidates, &narrowing);
    let standing = standing_for_key(&candidates, &key, &CheckRules::default(), &narrowing);
    assert_eq!(standing.answer.unwrap().receipt.id, newer_unsigned.receipt.id);
    let answer = answer_on_platform(&narrowed, &key, &CheckRules::default(), &current_platform());
    assert_eq!(answer.answer.unwrap().receipt.id, newer_unsigned.receipt.id);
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
    let id = &sealed.receipt.id;
    let local_file = repo.join(format!(".tensile/receipts/unit/{id}.json"));
    let directory_file = repo.join(format!("validation/tensile/unit/{id}.json"));
    let mut store = open_store(repo).unwrap();
    assert!(store.publish(&sealed, &names, RunScope::Whole, b"", &json!({})).unwrap().shared);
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
    fs::remove_file(repo.join(".tensile/index.json")).unwrap();
    let store = open_store(repo).unwrap();
    let candidates = store.receipts("unit");
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].receipt.build.as_deref(), Some(BUILD));
    assert!(signature_valid(&candidates[0].receipt));
    drop(store);
    fs::remove_dir_all(repo.join(".tensile")).unwrap();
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
    let (sealed, names) = matching(&key, &check, 100);
    assert_eq!(sealed.receipt.id, "7bdca488ac644ecb");
    let value: serde_json::Value = serde_json::from_str(&sealed.text).unwrap();
    assert!(value.get("build").is_none());
    assert!(value.get("signature").is_none());
    let mut store = open_store(repo).unwrap();
    assert!(store.publish(&sealed, &names, RunScope::Whole, b"", &json!({})).unwrap().shared);
    let file = repo.join(format!("validation/tensile/unit/{}.json", sealed.receipt.id));
    assert_eq!(read_receipt_file(&file).unwrap().id, sealed.receipt.id);
}
