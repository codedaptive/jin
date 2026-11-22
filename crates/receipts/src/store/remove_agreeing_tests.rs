use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::key::ReceiptKey;
use crate::lookup::{answer_for_key, dispute_for_key};
use crate::receipt::{seal_receipt, FailingTest, RunScope, Verdict};
use crate::store::open_store;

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

#[test]
fn disputed_receipts_are_preserved_and_report_only_previously_passed_tests() {
    for (case, proven_names, proven_list, failed_platform, expected_tests) in [
        ("unrelated test", &["t::old"][..], "t::old\n", "linux-x86_64", &[][..]),
        ("different platforms", &["t::flaky", "t::other"][..], "t::flaky\nt::other\n", "macos-arm64", &["t::flaky"][..]),
    ] {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (older, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, proven_names);
        let (failed, names) = test_receipt("unit", failed_platform, 2, Verdict::Failed, &["t::flaky"]);
        let mut receipt = failed.receipt;
        receipt.tests.passed = 0;
        receipt.tests.failed = 1;
        receipt.tests.failures = vec![FailingTest {
            name: "t::flaky".into(),
            place: "src/lib.rs:1".into(),
            message: "failed".into(),
        }];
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

        assert_eq!(store.remove_agreeing("unit", &key).unwrap(), Vec::<String>::new(), "{case}");
        for path in [&older_file, &failed_file, &older_list, &failed_list, &stray_list] {
            assert!(path.is_file(), "{case}: {}", path.display());
        }
        assert_eq!(fs::read(&index_file).unwrap(), b"stale index", "{case}");
        let candidates = store.receipts("unit");
        assert!(answer_for_key(&candidates, &key).is_none(), "{case}");
        let dispute = dispute_for_key(&candidates, &key).unwrap_or_else(|| panic!("{case}: no dispute"));
        assert_eq!(
            crate::lookup::disputed_tests(
                &dispute,
                |receipt| crate::directory::read_test_list(repo.path(), &receipt.check.id, &receipt.tests.list),
                |receipt| store.full_receipt(&receipt.id).map(|full| full.skipped_tests),
            ),
            expected_tests,
            "{case}"
        );
        let ids: Vec<_> = dispute.receipts.into_iter().map(|receipt| receipt.id).collect();
        assert_eq!(ids, vec![older.receipt.id, failed.receipt.id], "{case}");
    }
}
