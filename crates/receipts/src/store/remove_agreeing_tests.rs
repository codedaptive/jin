use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::key::ReceiptKey;
use crate::lookup::{answer_for_key, dispute_for_key};
use crate::receipt::{seal_receipt, FailingTest, RunScope, SealedReceipt, Verdict};
use crate::store::{open_store, Store};

#[test]
fn agreeing_receipts_remove_the_older_one_and_its_unreferenced_list() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (older, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::old"]);
    let (newer, names) = test_receipt("unit", "linux-x86_64", 3, Verdict::Proven, &["t::new"]);
    store.publish(&newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (mac, names) = test_receipt("unit", "macos-arm64", 2, Verdict::Proven, &["t::mac"]);
    store.publish(&mac, &names, RunScope::Whole, b"", &json!({})).unwrap();

    let folder = repo.path().join("validation/tensile/unit");
    let older_file = folder.join(format!("{}.json", older.receipt.id));
    let newer_file = folder.join(format!("{}.json", newer.receipt.id));
    let mac_file = folder.join(format!("{}.json", mac.receipt.id));
    let older_list = folder.join(format!("tests-{}.txt", older.receipt.tests.list));
    fs::write(&older_file, &older.text).unwrap();
    fs::write(&older_list, "t::old\n").unwrap();
    store.refresh().unwrap();
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };

    assert_eq!(store.remove_agreeing("unit", &key).unwrap(), vec![older.receipt.id.clone()]);
    assert!(!older_file.exists());
    assert!(newer_file.is_file());
    assert!(mac_file.is_file());
    assert!(!older_list.exists());
    assert!(folder.join(format!("tests-{}.txt", newer.receipt.tests.list)).is_file());
    assert!(folder.join(format!("tests-{}.txt", mac.receipt.tests.list)).is_file());
    let ids: Vec<_> = store.receipts("unit").into_iter().map(|stored| stored.receipt.id).collect();
    assert_eq!(ids.len(), 2);
    assert!(ids.contains(&newer.receipt.id));
    assert!(ids.contains(&mac.receipt.id));
    assert!(!ids.contains(&older.receipt.id));
}

/// A store holding a linux pass that ran `proven_names` (its list `proven_list`) and a failure of `t::flaky` on
/// `failed_platform`, after `remove_agreeing` has run; it asserts that call removed and touched nothing.
fn failure_beside_pass(
    proven_names: &[&str],
    proven_list: &str,
    failed_platform: &str,
) -> (TempDir, Store, SealedReceipt, SealedReceipt, ReceiptKey) {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (older, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, proven_names);
    let (failed, names) = test_receipt("unit", failed_platform, 2, Verdict::Failed, &["t::flaky"]);
    let mut receipt = failed.receipt;
    receipt.tests.passed = 0;
    receipt.tests.failed = 1;
    receipt.tests.failures =
        vec![FailingTest { name: "t::flaky".into(), place: "src/lib.rs:1".into(), message: "failed".into() }];
    let failed = seal_receipt(receipt);
    store.publish(&failed, &names, RunScope::Whole, b"", &json!({"t::flaky": "failed"})).unwrap();
    let folder = repo.path().join("validation/tensile/unit");
    let older_file = folder.join(format!("{}.json", older.receipt.id));
    let failed_file = folder.join(format!("{}.json", failed.receipt.id));
    let older_list = folder.join(format!("tests-{}.txt", older.receipt.tests.list));
    let failed_list = folder.join(format!("tests-{}.txt", failed.receipt.tests.list));
    fs::write(&older_file, &older.text).unwrap();
    fs::write(&older_list, proven_list).unwrap();
    store.refresh().unwrap();
    let index_file = repo.path().join(".tensile/index.json");
    fs::write(&index_file, b"stale index").unwrap();
    let stray_list = folder.join(format!("tests-{}.txt", "f".repeat(64)));
    fs::write(&stray_list, "t::stray\n").unwrap();
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };

    assert_eq!(store.remove_agreeing("unit", &key).unwrap(), Vec::<String>::new());
    for path in [&older_file, &failed_file, &older_list, &failed_list, &stray_list] {
        assert!(path.is_file(), "{}", path.display());
    }
    assert_eq!(fs::read(&index_file).unwrap(), b"stale index");
    (repo, store, older, failed, key)
}

#[test]
fn a_disputing_platform_keeps_its_receipts_and_names_only_tests_a_pass_passed() {
    let (repo, store, older, failed, key) = failure_beside_pass(&["t::old"], "t::old\n", "linux-x86_64");
    let candidates = store.receipts("unit");
    assert!(answer_for_key(&candidates, &key).is_none());
    let dispute = dispute_for_key(&candidates, &key).unwrap_or_else(|| panic!("no dispute"));
    assert_eq!(
        crate::lookup::disputed_tests(
            &dispute,
            |receipt| crate::directory::read_test_list(repo.path(), &receipt.check.id, &receipt.tests.list),
            |receipt| store.full_receipt(&receipt.id).map(|full| full.skipped_tests),
        ),
        Vec::<String>::new()
    );
    let ids: Vec<_> = dispute.receipts.into_iter().map(|receipt| receipt.id).collect();
    assert_eq!(ids, vec![older.receipt.id, failed.receipt.id]);
}

#[test]
fn a_failure_beside_a_pass_on_another_platform_is_kept_and_answers() {
    let (_repo, store, _older, failed, key) =
        failure_beside_pass(&["t::flaky", "t::other"], "t::flaky\nt::other\n", "macos-arm64");
    let candidates = store.receipts("unit");
    let answer = answer_for_key(&candidates, &key).unwrap_or_else(|| panic!("no answer"));
    assert_eq!(
        (answer.receipt.id.as_str(), answer.receipt.platform.as_str()),
        (failed.receipt.id.as_str(), "macos-arm64")
    );
    assert!(dispute_for_key(&candidates, &key).is_none());
}
