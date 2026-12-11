use std::fs;
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::key::ReceiptKey;
use crate::lock::acquire_lock;
use crate::platform::current_platform;
use crate::receipt::{seal_receipt_built, FailingTest, RunScope, Verdict};
use crate::store::{open_store, open_store_mode, publish_fixture, ReceiptsMode};

const BUILD: &str = "build-one";

fn key() -> ReceiptKey {
    ReceiptKey { code: "c0de".into(), definition: "ab12".into() }
}

#[test]
fn remove_agreeing_locked_parallel_removes_the_older_unsigned_receipt_and_keeps_the_agreeing_one() {
    // Each row: the check's `parallel` flag. Either way the same receipts go and stay.
    for parallel in [true, false] {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (unsigned, _) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::old"]);
        let (agreeing, _) = test_receipt("unit", &current_platform(), 2, Verdict::Proven, &["t::agree"]);
        let agreeing = seal_receipt_built(agreeing.receipt, BUILD);
        let (newer, names) = test_receipt("unit", &current_platform(), 3, Verdict::Proven, &["t::new"]);
        let newer = seal_receipt_built(newer.receipt, BUILD);
        let (newer, _) = publish_fixture(&mut store, &newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
        let folder = repo.path().join("validation/jin/unit");
        for (sealed, names) in [(&unsigned, "t::old\n"), (&agreeing, "t::agree\n")] {
            fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
            fs::write(folder.join(format!("tests-{}.txt", sealed.receipt.tests.list)), names).unwrap();
        }
        store.refresh();

        let removed =
            store.remove_agreeing_locked_parallel("unit", &key(), parallel, Duration::ZERO, &mut |_| {}).unwrap();

        assert_eq!(removed, vec![unsigned.receipt.id.clone()], "parallel {parallel}");
        assert!(!folder.join(format!("{}.json", unsigned.receipt.id)).exists(), "parallel {parallel}");
        assert!(folder.join(format!("{}.json", agreeing.receipt.id)).is_file(), "parallel {parallel}");
        assert!(folder.join(format!("{}.json", newer.receipt.id)).is_file(), "parallel {parallel}");
    }
}

#[test]
fn nothing_to_remove_returns_at_once_without_the_lock() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (newer, names) = test_receipt("unit", &current_platform(), 3, Verdict::Proven, &["t::new"]);
    let newer = seal_receipt_built(newer.receipt, BUILD);
    let (newer, _) = publish_fixture(&mut store, &newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let newer_file = repo.path().join(format!("validation/jin/unit/{}.json", newer.receipt.id));
    let index_file = repo.path().join(".jin/index.json");
    fs::write(&index_file, b"stale index").unwrap();
    let _held = acquire_lock(&store.lock_path(), Duration::ZERO, &mut |_| {}).unwrap();

    let removed = store
        .remove_agreeing_locked_parallel("unit", &key(), false, Duration::ZERO, &mut |_| panic!("took the lock"))
        .unwrap();

    assert_eq!(removed, Vec::<String>::new());
    assert!(newer_file.is_file());
    assert_eq!(fs::read(&index_file).unwrap(), b"stale index");
}

#[test]
fn an_older_unsigned_receipt_is_removed_under_the_lock() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (older, _) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::old"]);
    let (newer, names) = test_receipt("unit", &current_platform(), 3, Verdict::Proven, &["t::new"]);
    let newer = seal_receipt_built(newer.receipt, BUILD);
    let (newer, _) = publish_fixture(&mut store, &newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let folder = repo.path().join("validation/jin/unit");
    let older_file = folder.join(format!("{}.json", older.receipt.id));
    let newer_file = folder.join(format!("{}.json", newer.receipt.id));
    fs::write(&older_file, &older.text).unwrap();
    fs::write(folder.join(format!("tests-{}.txt", older.receipt.tests.list)), "t::old\n").unwrap();
    store.refresh();
    // Held by this test and let go on the first report of a wait, so the call must wait for it.
    let mut held = Some(acquire_lock(&store.lock_path(), Duration::ZERO, &mut |_| {}).unwrap());
    let mut waits = 0;

    let removed = store
        .remove_agreeing_locked_parallel("unit", &key(), false, Duration::ZERO, &mut |_| {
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
    let (older, _) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::old"]);
    let older = seal_receipt_built(older.receipt, BUILD);
    let (failed, names) = test_receipt("unit", &current_platform(), 2, Verdict::Failed, &["t::flaky"]);
    let mut receipt = failed.receipt;
    receipt.tests.passed = 0;
    receipt.tests.failed = 1;
    receipt.tests.failures =
        vec![FailingTest { name: "t::flaky".into(), place: "src/lib.rs:1".into(), message: "failed".into() }];
    let failed = seal_receipt_built(receipt, BUILD);
    let (failed, _) =
        publish_fixture(&mut store, &failed, &names, RunScope::Whole, b"", &json!({"t::flaky": "failed"})).unwrap();
    let folder = repo.path().join("validation/jin/unit");
    let older_file = folder.join(format!("{}.json", older.receipt.id));
    let failed_file = folder.join(format!("{}.json", failed.receipt.id));
    fs::write(&older_file, &older.text).unwrap();
    fs::write(folder.join(format!("tests-{}.txt", older.receipt.tests.list)), "t::old\n").unwrap();
    store.refresh();
    let index_file = repo.path().join(".jin/index.json");
    fs::write(&index_file, b"stale index").unwrap();
    let _held = acquire_lock(&store.lock_path(), Duration::ZERO, &mut |_| {}).unwrap();

    let removed = store
        .remove_agreeing_locked_parallel("unit", &key(), false, Duration::ZERO, &mut |_| panic!("took the lock"))
        .unwrap();

    assert_eq!(removed, Vec::<String>::new());
    assert!(older_file.is_file());
    assert!(failed_file.is_file());
    assert_eq!(fs::read(&index_file).unwrap(), b"stale index");
}

#[test]
fn a_local_store_removes_nothing_a_shared_one_would_and_takes_no_lock() {
    let rows =
        [("local", ReceiptsMode::Local { ccjin: "0.5.8".into() }, false), ("shared", ReceiptsMode::Shared, true)];
    for (case, mode, removed) in rows {
        let repo = TempDir::new().unwrap();
        let (older, _) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::old"]);
        let (newer, names) = test_receipt("unit", &current_platform(), 3, Verdict::Proven, &["t::new"]);
        let newer = seal_receipt_built(newer.receipt, BUILD);
        publish_fixture(&mut open_store(repo.path()).unwrap(), &newer, &names, RunScope::Whole, b"", &json!({}))
            .unwrap();
        let older_file = repo.path().join(format!("validation/jin/unit/{}.json", older.receipt.id));
        fs::write(&older_file, &older.text).unwrap();
        let mut store = open_store_mode(repo.path(), mode).unwrap();
        let held = (!removed).then(|| acquire_lock(&store.lock_path(), Duration::ZERO, &mut |_| {}).unwrap());

        let got = store
            .remove_agreeing_locked_parallel("unit", &key(), false, Duration::ZERO, &mut |_| panic!("took the lock"))
            .unwrap();
        drop(held);

        let expected = if removed { vec![older.receipt.id.clone()] } else { vec![] };
        assert_eq!(got, expected, "{case}");
        assert_eq!(older_file.exists(), !removed, "{case}");
    }
}
