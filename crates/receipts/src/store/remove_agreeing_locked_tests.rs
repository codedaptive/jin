use std::fs;
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::key::ReceiptKey;
use crate::lock::acquire_lock;
use crate::receipt::{seal_receipt_built, FailingTest, RunScope, Verdict};
use crate::store::open_store;

const BUILD: &str = "build-one";

fn key() -> ReceiptKey {
    ReceiptKey { code: "c0de".into(), definition: "ab12".into() }
}

#[test]
fn nothing_to_remove_returns_at_once_without_the_lock() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (newer, names) = test_receipt("unit", &crate::platform::current_platform(), 3, Verdict::Proven, &["t::new"]);
    let newer = seal_receipt_built(newer.receipt, BUILD);
    store.publish(&newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let newer_file = repo.path().join(format!("validation/tensile/unit/{}.json", newer.receipt.id));
    let index_file = repo.path().join(".tensile/index.json");
    fs::write(&index_file, b"stale index").unwrap();
    let _held = acquire_lock(&store.lock_path(), Duration::ZERO, &mut |_| {}).unwrap();

    let removed = store
        .remove_agreeing_locked("unit", &key(), Duration::ZERO, &mut |_| panic!("took the lock"))
        .unwrap();

    assert_eq!(removed, Vec::<String>::new());
    assert!(newer_file.is_file());
    assert_eq!(fs::read(&index_file).unwrap(), b"stale index");
}

#[test]
fn an_older_agreeing_receipt_is_removed_under_the_lock() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (older, _) = test_receipt("unit", &crate::platform::current_platform(), 1, Verdict::Proven, &["t::old"]);
    let older = seal_receipt_built(older.receipt, BUILD);
    let (newer, names) = test_receipt("unit", &crate::platform::current_platform(), 3, Verdict::Proven, &["t::new"]);
    let newer = seal_receipt_built(newer.receipt, BUILD);
    store.publish(&newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let folder = repo.path().join("validation/tensile/unit");
    let older_file = folder.join(format!("{}.json", older.receipt.id));
    let newer_file = folder.join(format!("{}.json", newer.receipt.id));
    fs::write(&older_file, &older.text).unwrap();
    fs::write(folder.join(format!("tests-{}.txt", older.receipt.tests.list)), "t::old\n").unwrap();
    store.refresh().unwrap();
    // Held by this test and let go on the first report of a wait, so the call must wait for it.
    let mut held = Some(acquire_lock(&store.lock_path(), Duration::ZERO, &mut |_| {}).unwrap());
    let mut waits = 0;

    let removed = store
        .remove_agreeing_locked("unit", &key(), Duration::ZERO, &mut |_| {
            waits += 1;
            held.take();
        })
        .unwrap();

    assert_eq!(removed, vec![older.receipt.id.clone()]);
    assert!(waits >= 1);
    assert!(!older_file.exists());
    assert!(newer_file.is_file());
}

#[test]
fn two_receipts_on_one_platform_with_nothing_agreeing_take_no_lock() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (older, _) = test_receipt("unit", &crate::platform::current_platform(), 1, Verdict::Proven, &["t::old"]);
    let older = seal_receipt_built(older.receipt, BUILD);
    let (failed, names) = test_receipt("unit", &crate::platform::current_platform(), 2, Verdict::Failed, &["t::flaky"]);
    let mut receipt = failed.receipt;
    receipt.tests.passed = 0;
    receipt.tests.failed = 1;
    receipt.tests.failures =
        vec![FailingTest { name: "t::flaky".into(), place: "src/lib.rs:1".into(), message: "failed".into() }];
    let failed = seal_receipt_built(receipt, BUILD);
    store.publish(&failed, &names, RunScope::Whole, b"", &json!({"t::flaky": "failed"})).unwrap();
    let folder = repo.path().join("validation/tensile/unit");
    let older_file = folder.join(format!("{}.json", older.receipt.id));
    let failed_file = folder.join(format!("{}.json", failed.receipt.id));
    fs::write(&older_file, &older.text).unwrap();
    fs::write(folder.join(format!("tests-{}.txt", older.receipt.tests.list)), "t::old\n").unwrap();
    store.refresh().unwrap();
    let index_file = repo.path().join(".tensile/index.json");
    fs::write(&index_file, b"stale index").unwrap();
    let _held = acquire_lock(&store.lock_path(), Duration::ZERO, &mut |_| {}).unwrap();

    let removed = store
        .remove_agreeing_locked("unit", &key(), Duration::ZERO, &mut |_| panic!("took the lock"))
        .unwrap();

    assert_eq!(removed, Vec::<String>::new());
    assert!(older_file.is_file());
    assert!(failed_file.is_file());
    assert_eq!(fs::read(&index_file).unwrap(), b"stale index");
}
