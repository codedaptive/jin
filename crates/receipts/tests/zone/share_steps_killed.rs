use std::{collections::BTreeMap, fs, path::Path, time::Duration};

use receipts::{
    answer_on_platform, check_dir, current_platform, dispute_for_check, key_of, open_store, proof_at_commit,
    read_directory, seal_full_receipt_built, seal_receipt, seal_receipt_built,
    test_list_hash, test_list_name, test_list_text, CheckPart, CheckRules, CodePart, FullReceipt, LogPart,
    Outcome, Receipt, RunScope, SealedReceipt, Store, StoredReceipt, TestsPart, TimePart, Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;

fn receipt(check: &str, names: &[String], started_ms: u64, verdict: Verdict) -> SealedReceipt {
    seal_receipt(Receipt {
        id: String::new(),
        check: CheckPart {
            id: check.into(), kind: "test".into(), level: Some("unit".into()),
            definition: json!({"command": "test"}), definition_hash: "abcd".into(),
        },
        code: CodePart {
            before: "1234".into(), after: "1234".into(), cover: "whole".into(),
            paths: vec!["src".into()], files: BTreeMap::new(), commit: None, clean: None,
            sealed: false, outside: Vec::new(), ..Default::default()
        },
        platform: current_platform(), tools: BTreeMap::new(), machine: "test-machine".into(),
        outcome: Outcome { verdict, reason: "completed".into(), exit_code: Some(0) },
        tests: TestsPart {
            passed: 2, failed: 0, skipped: 0, failures: Vec::new(), list: test_list_hash(names),
            earlier_list: None, missing: Vec::new(),
        },
        flaky: Vec::new(), selection: "all".into(), reach: None, only: None,
        time: TimePart { started_ms, wall_seconds: 1.0, cpu_seconds: 0.5, build_seconds: None, load: None, other_load: None },
        // The `LogPart` of the log `publish` below keeps, b"log" (its SHA-256 worked out with `shasum -a 256`), so
        // publishing seals the receipt again to the same id: the kill cases block the path of an id whose publish
        // then fails, and a failed publish returns no receipt.
        durations: None,
        log: LogPart { chars: 3, hash: "836ff184e7b41b1e13cb5fd89fa1de98dbbab99e9d2918913ff43b86a5c7c213".into() },
        build: None, signature: None,
    })
}

fn other_key(sealed: SealedReceipt) -> SealedReceipt {
    let mut receipt = sealed.receipt;
    receipt.code.before = "5678".into();
    receipt.code.after = "5678".into();
    seal_receipt(receipt)
}

fn names(name: &str) -> Vec<String> {
    vec![format!("suite::{name}")]
}

/// True when the receipt was kept; a kept receipt has the id it was sealed with (see `receipt`).
fn publish(store: &mut Store, sealed: &SealedReceipt, names: &[String]) -> bool {
    let published = publish_fixture(store, sealed, names, RunScope::Whole, b"log", &json!({}));
    if let Ok((kept, _)) = &published {
        assert_eq!(kept.receipt.id, sealed.receipt.id);
    }
    published.is_ok()
}

fn directory(repo: &Path, check: &str) -> Vec<StoredReceipt> {
    read_directory(repo).receipts.into_iter()
        .filter(|r| r.check.id == check && r.platform == current_platform())
        .map(|receipt| StoredReceipt { receipt, scope: RunScope::Whole, in_directory: true })
        .collect()
}

fn assert_only(repo: &Path, check: &str, expected: &SealedReceipt) {
    let found = directory(repo, check);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].receipt.id, expected.receipt.id);
    let store = open_store(repo).unwrap();
    let candidates: Vec<_> = store.receipts(check).into_iter().filter(|r| r.in_directory).collect();
    let answer = answer_on_platform(&candidates, &key_of(&expected.receipt), &CheckRules::default(), &current_platform());
    assert_eq!(answer.answer.unwrap().receipt.id, expected.receipt.id);
}

fn reopen(repo: &Path) -> Store {
    let part = repo.join(format!(".jin/tmp/{}-0.part", i32::MAX));
    fs::write(&part, b"unfinished").unwrap();
    let store = open_store(repo).unwrap();
    assert!(!part.exists());
    store
}

fn list(repo: &Path, check: &str, sealed: &SealedReceipt) -> std::path::PathBuf {
    check_dir(repo, check).join(test_list_name(&sealed.receipt.tests.list))
}

#[cfg(unix)]
struct ReadOnly(std::path::PathBuf);

#[cfg(unix)]
impl ReadOnly {
    fn new(path: &Path) -> Self {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o555)).unwrap();
        Self(path.to_owned())
    }
}

#[cfg(unix)]
impl Drop for ReadOnly {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn r0_killed_inside_keep_local() {
    let repo = TempDir::new().unwrap();
    let old_names = names("old");
    let new_names = names("new");
    let old = other_key(receipt("unit", &old_names, 100, Verdict::Proven));
    let new = receipt("unit", &new_names, 200, Verdict::Failed);
    let later = receipt("unit", &new_names, 300, Verdict::Proven);
    let mut store = open_store(repo.path()).unwrap();
    assert!(publish(&mut store, &old, &old_names));
    let local = repo.path().join(".jin/receipts/unit");
    let obstruction = local.join(format!("{}.json", new.receipt.id));
    let orphan = local.join(format!("{}.scope", new.receipt.id));
    fs::create_dir(&obstruction).unwrap();
    assert!(!publish(&mut store, &new, &new_names));
    assert_only(repo.path(), "unit", &old);
    assert!(orphan.is_file());
    assert!(!obstruction.is_file());
    drop(store);
    fs::remove_dir(obstruction).unwrap();
    let mut store = reopen(repo.path());
    assert!(publish(&mut store, &later, &new_names));
    assert!(!orphan.exists(), "orphan scope must be removed by the next publish");
    assert_only(repo.path(), "unit", &later);
}

#[cfg(unix)]
#[test]
fn r1_killed_before_list_write() {
    let repo = TempDir::new().unwrap();
    let old_names = names("old");
    let new_names = names("new");
    let old = other_key(receipt("unit", &old_names, 100, Verdict::Proven));
    let new = receipt("unit", &new_names, 200, Verdict::Failed);
    let later = receipt("unit", &new_names, 300, Verdict::Proven);
    let mut store = open_store(repo.path()).unwrap();
    assert!(publish(&mut store, &old, &old_names));
    let read_only = ReadOnly::new(&check_dir(repo.path(), "unit"));
    assert!(
        fs::write(check_dir(repo.path(), "unit").join("probe"), b"").is_err(),
        "run the zone tests as a non-root user: 0555 does not stop root"
    );
    assert!(!publish(&mut store, &new, &new_names));
    assert_only(repo.path(), "unit", &old);
    assert!(!list(repo.path(), "unit", &new).exists());
    drop(read_only);
    drop(store);
    let mut store = reopen(repo.path());
    assert!(publish(&mut store, &later, &new_names));
    assert_only(repo.path(), "unit", &later);
    assert!(!list(repo.path(), "unit", &old).exists());
}

#[cfg(unix)]
#[test]
fn r2_killed_during_removal_from_legacy_folder() {
    let repo = TempDir::new().unwrap();
    let old_names = names("old");
    let new_names = names("new");
    let first = receipt("Unit", &old_names, 100, Verdict::Proven);
    let legacy_receipt = receipt("Unit", &old_names, 50, Verdict::Proven);
    let new = seal_full_receipt_built(FullReceipt {
        receipt: receipt("Unit", &new_names, 200, Verdict::Failed).receipt,
        replaces: vec![legacy_receipt.receipt.id.clone()], settles: vec![], numbers: vec![], reproduces: None, skipped_tests: vec![], not_counted: false,
    }, "build-one").unwrap();
    let later = other_key(receipt("Unit", &new_names, 300, Verdict::Proven));
    let mut store = open_store(repo.path()).unwrap();
    assert!(publish(&mut store, &first, &old_names));
    let legacy = repo.path().join("validation/jin/Unit");
    fs::create_dir(&legacy).unwrap();
    fs::write(legacy.join(format!("{}.json", legacy_receipt.receipt.id)), &legacy_receipt.text).unwrap();
    fs::write(legacy.join(test_list_name(&legacy_receipt.receipt.tests.list)), test_list_text(&old_names)).unwrap();
    let read_only = ReadOnly::new(&legacy);
    assert!(
        fs::write(legacy.join("probe"), b"").is_err(),
        "run the zone tests as a non-root user: 0555 does not stop root"
    );
    assert!(!publish(&mut store, &new, &new_names));
    let found = directory(repo.path(), "Unit");
    drop(read_only);
    drop(store);
    let store = open_store(repo.path()).unwrap();
    let candidates: Vec<_> = store.receipts("Unit").into_iter().filter(|r| r.in_directory).collect();
    let key = key_of(&new.receipt);
    let answer = answer_on_platform(&candidates, &key, &CheckRules::default(), &current_platform());
    let dispute = dispute_for_check(&candidates, &key, &CheckRules::default());
    drop(store);
    let mut store = reopen(repo.path());
    assert!(publish(&mut store, &later, &new_names));
    assert_only(repo.path(), "Unit", &later);
    assert_eq!(found.len(), 2);
    assert!(found.iter().any(|r| r.receipt.id == new.receipt.id));
    assert!(found.iter().any(|r| r.receipt.id == legacy_receipt.receipt.id));
    assert_eq!(answer.answer.as_ref().map(|a| (&a.receipt.id, a.receipt.outcome.verdict)),
        Some((&new.receipt.id, Verdict::Failed)));
    assert!(dispute.is_none());
}

#[test]
fn r3_killed_before_receipt_rename() {
    let repo = TempDir::new().unwrap();
    let old_names = names("old");
    let new_names = names("new");
    let old = receipt("unit", &old_names, 100, Verdict::Proven);
    let new = receipt("unit", &new_names, 200, Verdict::Failed);
    let key = key_of(&old.receipt);
    assert_eq!(key, key_of(&new.receipt));
    let mut store = open_store(repo.path()).unwrap();
    assert!(publish(&mut store, &old, &old_names));
    let obstruction = check_dir(repo.path(), "unit").join(format!("{}.json", new.receipt.id));
    fs::create_dir(&obstruction).unwrap();
    assert!(!publish(&mut store, &new, &new_names));
    assert_only(repo.path(), "unit", &old);
    assert!(list(repo.path(), "unit", &new).is_file());
    drop(store);
    fs::remove_dir(obstruction).unwrap();
    let mut store = reopen(repo.path());
    store.remove_agreeing_locked_parallel("unit", &key, false, Duration::ZERO, &mut |_| {}).unwrap();
    assert!(!list(repo.path(), "unit", &new).exists());
    assert_only(repo.path(), "unit", &old);
}

fn replacement_pair(repo: &Path, names_old: bool) -> (Store, SealedReceipt, SealedReceipt) {
    let old_names = names("old");
    let new_names = names("new");
    let old = receipt("unit", &old_names, 100, Verdict::Proven);
    let new = seal_full_receipt_built(FullReceipt {
        receipt: receipt("unit", &new_names, 200, Verdict::Failed).receipt,
        replaces: if names_old { vec![old.receipt.id.clone()] } else { vec![] },
        settles: vec![],
        numbers: vec![], reproduces: None, skipped_tests: vec![], not_counted: false,
    }, "build-one").unwrap();
    let folder = check_dir(repo, "unit");
    fs::create_dir_all(&folder).unwrap();
    for (sealed, names) in [(&old, &old_names), (&new, &new_names)] {
        fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
        fs::write(folder.join(test_list_name(&sealed.receipt.tests.list)), test_list_text(names)).unwrap();
    }
    (open_store(repo).unwrap(), old, new)
}

#[test]
fn names_old_answers_from_new_alone() {
    let repo = TempDir::new().unwrap();
    let (store, old, new) = replacement_pair(repo.path(), true);
    let key = key_of(&new.receipt);
    let candidates: Vec<_> = store.receipts("unit").into_iter().filter(|r| r.in_directory).collect();
    assert_eq!(store.receipt(&old.receipt.id).unwrap().receipt.id, old.receipt.id);
    let answer = answer_on_platform(&candidates, &key, &CheckRules::default(), &current_platform());
    assert_eq!(answer.answer.as_ref().map(|a| (&a.receipt.id, a.receipt.outcome.verdict)),
        Some((&new.receipt.id, Verdict::Failed)));
    assert!(dispute_for_check(&candidates, &key, &CheckRules::default()).is_none());
}

#[test]
fn disagreeing_naming_neither_still_dispute() {
    let repo = TempDir::new().unwrap();
    let (store, _, new) = replacement_pair(repo.path(), false);
    let key = key_of(&new.receipt);
    let candidates: Vec<_> = store.receipts("unit").into_iter().filter(|r| r.in_directory).collect();
    assert!(dispute_for_check(&candidates, &key, &CheckRules::default()).is_some());
    assert!(answer_on_platform(&candidates, &key, &CheckRules::default(), &current_platform()).answer.is_none());
}

#[test]
fn names_old_answers_from_new_alone_at_commit() {
    use crate::git_support::{check, commit, init, key, matching, CHECK};
    let repo = TempDir::new().unwrap();
    init(repo.path());
    let check = check(CHECK);
    let key = key(repo.path(), &check);
    let (plain, names) = matching(&key, &check, 100);
    let old = seal_receipt_built(plain.receipt, "build-one");
    let (plain, _) = matching(&key, &check, 200);
    let mut failed = plain.receipt;
    failed.outcome.verdict = Verdict::Failed;
    let new = seal_full_receipt_built(FullReceipt {
        receipt: failed, replaces: vec![old.receipt.id.clone()], settles: vec![],
        numbers: vec![], reproduces: None, skipped_tests: vec![], not_counted: false,
    }, "build-one").unwrap();
    let folder = check_dir(repo.path(), "unit");
    fs::create_dir_all(&folder).unwrap();
    for sealed in [&old, &new] {
        fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    }
    fs::write(folder.join(test_list_name(&old.receipt.tests.list)), test_list_text(&names)).unwrap();
    commit(repo.path(), "both receipts");
    let proof = proof_at_commit(repo.path(), "HEAD", &|_| vec![]).unwrap();
    assert!(proof.refused.is_empty());
    assert_eq!(proof.checks.len(), 1);
    assert_eq!(proof.checks[0].receipt.as_ref().map(|r| (&r.id, r.outcome.verdict)),
        Some((&new.receipt.id, Verdict::Failed)));
}

#[test]
fn r4_killed_before_list_sweep() {
    let repo = TempDir::new().unwrap();
    let old_names = names("old");
    let new_names = names("new");
    let old = receipt("unit", &old_names, 100, Verdict::Proven);
    let new = receipt("unit", &new_names, 200, Verdict::Proven);
    let key = key_of(&old.receipt);
    assert_eq!(key, key_of(&new.receipt));
    let mut store = open_store(repo.path()).unwrap();
    assert!(publish(&mut store, &old, &old_names));
    let obstruction = check_dir(repo.path(), "unit").join("tests-0.txt");
    fs::create_dir(&obstruction).unwrap();
    assert!(!publish(&mut store, &new, &new_names));
    assert_eq!(directory(repo.path(), "unit").len(), 2);
    assert!(list(repo.path(), "unit", &old).is_file());
    drop(store);
    fs::remove_dir(obstruction).unwrap();
    let mut store = reopen(repo.path());
    store.remove_agreeing_locked_parallel("unit", &key, false, Duration::ZERO, &mut |_| {}).unwrap();
    assert!(list(repo.path(), "unit", &old).is_file());
    assert!(list(repo.path(), "unit", &new).is_file());
    let found = directory(repo.path(), "unit");
    assert_eq!(found.len(), 2);
    assert!(found.iter().any(|r| r.receipt.id == old.receipt.id));
    assert!(found.iter().any(|r| r.receipt.id == new.receipt.id));
}
