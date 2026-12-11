use std::{fs, path::{Path, PathBuf}, time::Duration};

use receipts::{
    answer_on_platform, check_dir, current_platform, key_of, open_store, open_store_mode,
    proof_at_commit_local, run_log_line_valid, seal_full_receipt_built, seal_receipt_built,
    CheckRules, FullReceipt, Narrowing, Published, ReceiptsMode, RunScope, SealedReceipt, Store,
    Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::{git_support, store::publish_fixture, support::receipt};

fn local(root: &Path) -> Store {
    open_store_mode(root, ReceiptsMode::Local { ccjin: "0.5.8".into() }).unwrap()
}

fn fixture(platform: &str, started: u64) -> (SealedReceipt, Vec<String>) {
    let (plain, _, names) = receipt(RunScope::Whole, platform, started, Verdict::Proven);
    let mut r = plain.receipt;
    r.code.before = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".into();
    r.code.after = r.code.before.clone();
    (seal_receipt_built(r, "build-one"), names)
}

fn publish(store: &mut Store, receipt: &SealedReceipt, names: &[String], scope: RunScope) -> (SealedReceipt, Published) {
    publish_fixture(store, receipt, names, scope, b"", &json!([{ "name": "suite::two" }, { "name": "suite::one" }])).unwrap()
}

fn files(root: &Path) -> Vec<PathBuf> {
    if !root.exists() {
        return vec![];
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.push(path);
        }
    }
    found.sort();
    found
}

#[test]
fn publish_local_writes_only_a_log_for_a_shareable_run() {
    for (scope, logged) in [(RunScope::Whole, true), (RunScope::Failed, false)] {
        let repo = TempDir::new().unwrap();
        let mut store = local(repo.path());
        let platform = current_platform();
        let (sealed, names) = fixture(&platform, 1_700_000_000_000);
        let (sealed, published) = publish(&mut store, &sealed, &names, scope);
        assert_eq!(published, Published { shared: false, removed: vec![] }, "{scope:?}");
        let log = check_dir(repo.path(), "unit").join("runs.log");
        assert_eq!(files(&repo.path().join("validation/jin")), if logged { vec![log.clone()] } else { vec![] }, "{scope:?}");
        if logged {
            let text = fs::read_to_string(log).unwrap();
            let lines: Vec<_> = text.lines().collect();
            assert_eq!(lines.len(), 1);
            let line = lines[0];
            assert!(run_log_line_valid(line), "{line}");
            assert!(line.contains(&format!("receipt={}", sealed.receipt.id)));
            assert!(line.contains(&format!(" {platform} ")));
            assert!(line.contains("ccjin=0.5.8"));
            assert!(line.contains("code=0123456789abcdef"));
        }
    }
}

#[test]
fn local_store_answers_until_deleted() {
    let repo = TempDir::new().unwrap();
    let platform = current_platform();
    let (sealed, names) = fixture(&platform, 100);
    let mut store = local(repo.path());
    let (sealed, _) = publish(&mut store, &sealed, &names, RunScope::Whole);
    drop(store);
    let store = local(repo.path());
    let candidates = store.receipts("unit");
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].receipt.id, sealed.receipt.id);
    assert!(!candidates[0].in_directory);
    let answer = answer_on_platform(&candidates, &key_of(&sealed.receipt), &CheckRules::default(), &platform).answer.unwrap();
    assert_eq!(answer.receipt.id, sealed.receipt.id);
    assert!(!answer.in_directory);
    drop(store);
    fs::remove_dir_all(repo.path().join(".jin")).unwrap();
    let store = local(repo.path());
    let candidates = store.receipts("unit");
    assert!(candidates.is_empty());
    assert!(answer_on_platform(&candidates, &key_of(&sealed.receipt), &CheckRules::default(), &platform).answer.is_none());
}

#[test]
fn directory_receipt_still_answers_after_switch_to_local() {
    let repo = TempDir::new().unwrap();
    let platform = current_platform();
    let (first, names) = fixture(&platform, 100);
    let mut shared = open_store(repo.path()).unwrap();
    let (first, _) = publish(&mut shared, &first, &names, RunScope::Whole);
    let file = check_dir(repo.path(), "unit").join(format!("{}.json", first.receipt.id));
    assert!(file.is_file());
    drop(shared);
    let mut store = local(repo.path());
    let candidates = store.receipts("unit");
    assert!(candidates.iter().any(|r| r.receipt.id == first.receipt.id && r.in_directory));
    let answer = answer_on_platform(&candidates, &key_of(&first.receipt), &CheckRules::default(), &platform).answer.unwrap();
    assert_eq!(answer.receipt.id, first.receipt.id);
    assert!(answer.in_directory);
    let (second, names) = fixture(&platform, 200);
    let (_, published) = publish(&mut store, &second, &names, RunScope::Whole);
    assert_eq!(published, Published { shared: false, removed: vec![] });
    assert!(file.is_file());
}

#[test]
fn write_back_waits_until_shared_mode() {
    let repo = TempDir::new().unwrap();
    let (sealed, names) = fixture(&current_platform(), 100);
    let mut store = local(repo.path());
    let (sealed, _) = publish(&mut store, &sealed, &names, RunScope::Whole);
    let file = check_dir(repo.path(), "unit").join(format!("{}.json", sealed.receipt.id));
    assert!(!store.write_back_narrowed_locked_parallel(&sealed.receipt.id, &Narrowing::default(), false, Duration::from_millis(10), &mut |_| {}).unwrap());
    assert!(!file.exists());
    drop(store);
    let mut shared = open_store(repo.path()).unwrap();
    assert!(shared.write_back_narrowed_locked_parallel(&sealed.receipt.id, &Narrowing::default(), false, Duration::from_millis(10), &mut |_| {}).unwrap());
    assert!(file.is_file());
}

#[test]
fn local_replaces_filters_store_receipts_but_shared_does_not() {
    let repo = TempDir::new().unwrap();
    let platform = current_platform();
    let mut store = local(repo.path());
    let (first, names) = fixture(&platform, 100);
    let (first, _) = publish(&mut store, &first, &names, RunScope::Whole);
    let (second, _) = fixture(&platform, 200);
    let second = seal_full_receipt_built(FullReceipt {
        receipt: second.receipt, replaces: vec![first.receipt.id.clone()], ..Default::default()
    }, "build-one").unwrap();
    let (second, _) = publish(&mut store, &second, &names, RunScope::Whole);
    let candidates = store.receipts("unit");
    assert!(!candidates.iter().any(|r| r.receipt.id == first.receipt.id));
    assert!(candidates.iter().any(|r| r.receipt.id == second.receipt.id));
    assert!(store.replaced_on_platform("unit", &key_of(&first.receipt), &platform).contains(&first.receipt.id));
    drop(store);
    let shared = open_store(repo.path()).unwrap();
    assert!(shared.receipts("unit").iter().any(|r| r.receipt.id == first.receipt.id));
}

#[test]
fn local_failed_scope_namer_does_not_filter_what_it_replaces() {
    let repo = TempDir::new().unwrap();
    let platform = current_platform();
    let mut store = local(repo.path());
    let (first, names) = fixture(&platform, 100);
    let (first, _) = publish(&mut store, &first, &names, RunScope::Whole);
    let (failed, _) = fixture(&platform, 200);
    let failed = seal_full_receipt_built(FullReceipt {
        receipt: failed.receipt, replaces: vec![first.receipt.id.clone()], ..Default::default()
    }, "build-one").unwrap();
    publish(&mut store, &failed, &names, RunScope::Failed);
    assert!(store.receipts("unit").iter().any(|r| r.receipt.id == first.receipt.id));
}

#[test]
fn local_proof_disappears_with_the_store() {
    let repo = TempDir::new().unwrap();
    git_support::init(repo.path());
    let check = git_support::check(git_support::CHECK);
    let key = git_support::key(repo.path(), &check);
    let (plain, names) = git_support::matching(&key, &check, 100);
    let sealed = seal_receipt_built(plain.receipt, "build-one");
    let mut store = local(repo.path());
    let (sealed, _) = publish(&mut store, &sealed, &names, RunScope::Whole);
    let proof = proof_at_commit_local(repo.path(), "HEAD", &|_| vec![], &Narrowing::default(), &store).unwrap();
    assert_eq!(proof.proof.checks.len(), 1);
    assert_eq!(proof.proof.checks[0].receipt.as_ref().unwrap().id, sealed.receipt.id);
    assert_eq!(proof.local, vec![true]);
    drop(store);
    fs::remove_dir_all(repo.path().join(".jin")).unwrap();
    let store = local(repo.path());
    let proof = proof_at_commit_local(repo.path(), "HEAD", &|_| vec![], &Narrowing::default(), &store).unwrap();
    assert_eq!(proof.proof.checks.len(), 1);
    assert!(proof.proof.checks[0].receipt.is_none());
    assert_eq!(proof.local, vec![false]);
}

#[test]
fn listed_test_names_uses_store_or_directory() {
    for shared in [false, true] {
        let repo = TempDir::new().unwrap();
        let mut store = if shared { open_store(repo.path()).unwrap() } else { local(repo.path()) };
        let (sealed, mut names) = fixture(&current_platform(), 100);
        names.reverse();
        let results = if shared { json!({}) } else { json!([{ "name": "suite::two" }, { "name": "suite::one" }]) };
        let (sealed, _) = publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"", &results).unwrap();
        drop(store);
        let store = if shared { open_store(repo.path()).unwrap() } else { local(repo.path()) };
        assert_eq!(store.listed_test_names(&sealed.receipt.id), Some(vec!["suite::one".into(), "suite::two".into()]), "shared={shared}");
    }
}
