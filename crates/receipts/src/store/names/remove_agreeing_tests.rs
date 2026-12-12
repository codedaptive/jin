use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::key::ReceiptKey;
use crate::lookup::{answer_on_platform, dispute_for_check, CheckRules};
use crate::platform::current_platform;
use crate::receipt::{seal_receipt_built, FailingTest, RunScope, SealedReceipt, Verdict};
use crate::store::{open_store, open_store_mode, publish_fixture, ReceiptsMode, Store};

const BUILD: &str = "build-one";

#[test]
fn removes_only_this_platforms_older_unsigned_receipt_and_its_unreferenced_list() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let current = crate::platform::current_platform();
    let other = if current == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" };
    let (older, _) = test_receipt("unit", &current, 1, Verdict::Proven, &["t::old"]);
    let (agreeing, _) = test_receipt("unit", &current, 2, Verdict::Proven, &["t::agree"]);
    let agreeing = seal_receipt_built(agreeing.receipt, BUILD);
    let (newer, names) = test_receipt("unit", &current, 3, Verdict::Proven, &["t::new"]);
    let newer = seal_receipt_built(newer.receipt, BUILD);
    let (newer, _) = publish_fixture(&mut store, &newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (other_older, _) = test_receipt("unit", other, 2, Verdict::Proven, &["t::other_old"]);
    let (other_newer, names) = test_receipt("unit", other, 4, Verdict::Proven, &["t::other_new"]);
    let other_newer = seal_receipt_built(other_newer.receipt, BUILD);
    let (other_newer, _) =
        publish_fixture(&mut store, &other_newer, &names, RunScope::Whole, b"", &json!({})).unwrap();

    let folder = repo.path().join("validation/jin/unit");
    let file = |id: &str| folder.join(format!("{id}.json"));
    let list = |hash: &str| folder.join(format!("tests-{hash}.txt"));
    for (sealed, names) in [(&older, "t::old\n"), (&agreeing, "t::agree\n"), (&other_older, "t::other_old\n")] {
        fs::write(file(&sealed.receipt.id), &sealed.text).unwrap();
        fs::write(list(&sealed.receipt.tests.list), names).unwrap();
    }
    store.refresh();
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };

    assert_eq!(store.remove_agreeing("unit", &key).unwrap(), vec![older.receipt.id.clone()]);
    assert!(!file(&older.receipt.id).exists());
    assert!(!list(&older.receipt.tests.list).exists());
    for kept in [&agreeing, &newer, &other_older, &other_newer] {
        assert!(file(&kept.receipt.id).is_file(), "{}", kept.receipt.id);
        assert!(list(&kept.receipt.tests.list).is_file(), "{}", kept.receipt.id);
    }
    let mut ids: Vec<_> = store.receipts("unit").into_iter().map(|stored| stored.receipt.id).collect();
    ids.sort();
    let mut expected =
        vec![agreeing.receipt.id.clone(), newer.receipt.id.clone(), other_older.receipt.id, other_newer.receipt.id];
    expected.sort();
    assert_eq!(ids, expected);
}

#[test]
fn remove_agreeing_keeps_legacy_list_named_by_other_folder() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let current = current_platform();
    let other = if current == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" };
    let (older, _) = test_receipt("Unit", &current, 1, Verdict::Proven, &["t::old"]);
    let (newer, names) = test_receipt("Unit", &current, 3, Verdict::Proven, &["t::new"]);
    let newer = seal_receipt_built(newer.receipt, BUILD);
    publish_fixture(&mut store, &newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (other_receipt, names) = test_receipt("Unit", other, 2, Verdict::Proven, &["t::other"]);
    let mut other_receipt = other_receipt.receipt.clone();
    other_receipt.tests.earlier_list = Some("e4a2".into());
    let other_receipt = seal_receipt_built(other_receipt, BUILD);
    publish_fixture(&mut store, &other_receipt, &names, RunScope::Whole, b"", &json!({})).unwrap();

    let legacy = repo.path().join("validation/jin/Unit");
    fs::create_dir_all(&legacy).unwrap();
    let older_file = legacy.join(format!("{}.json", older.receipt.id));
    let older_list = legacy.join(format!("tests-{}.txt", older.receipt.tests.list));
    let named_list = legacy.join("tests-e4a2.txt");
    fs::write(&older_file, &older.text).unwrap();
    fs::write(&older_list, "t::old\n").unwrap();
    fs::write(&named_list, "t::saved\n").unwrap();
    store.refresh();
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };

    assert_eq!(store.remove_agreeing("Unit", &key).unwrap(), vec![older.receipt.id.clone()]);
    assert!(!older_file.exists());
    assert!(!older_list.exists());
    assert!(named_list.is_file());
}

#[test]
fn a_removal_answers_its_ids_when_the_index_cannot_be_saved() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let current = current_platform();
    let (older, _) = test_receipt("unit", &current, 1, Verdict::Proven, &["t::old"]);
    let (newer, names) = test_receipt("unit", &current, 3, Verdict::Proven, &["t::new"]);
    let newer = seal_receipt_built(newer.receipt, BUILD);
    publish_fixture(&mut store, &newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let older_file = repo.path().join(format!("validation/jin/unit/{}.json", older.receipt.id));
    fs::write(&older_file, &older.text).unwrap();
    store.refresh();
    let index_file = repo.path().join(".jin/index.json");
    fs::remove_file(&index_file).unwrap();
    fs::create_dir(&index_file).unwrap();
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };

    assert_eq!(store.remove_agreeing("unit", &key).unwrap(), vec![older.receipt.id.clone()]);
    assert!(!older_file.exists());
    assert!(index_file.is_dir());
}

/// A store holding a current-platform pass that ran `proven_names` (its list `proven_list`) and a failure of `t::flaky` on
/// `failed_platform`, after `remove_agreeing` has run; it asserts that call removed and touched nothing.
fn failure_beside_pass(
    proven_names: &[&str],
    proven_list: &str,
    failed_platform: &str,
) -> (TempDir, Store, SealedReceipt, SealedReceipt, ReceiptKey) {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (older, _) = test_receipt("unit", &crate::platform::current_platform(), 1, Verdict::Proven, proven_names);
    let older = seal_receipt_built(older.receipt, BUILD);
    let (failed, names) = test_receipt("unit", failed_platform, 2, Verdict::Failed, &["t::flaky"]);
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
    let older_list = folder.join(format!("tests-{}.txt", older.receipt.tests.list));
    let failed_list = folder.join(format!("tests-{}.txt", failed.receipt.tests.list));
    fs::write(&older_file, &older.text).unwrap();
    fs::write(&older_list, proven_list).unwrap();
    store.refresh();
    let index_file = repo.path().join(".jin/index.json");
    fs::write(&index_file, b"stale index").unwrap();
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };

    assert_eq!(store.remove_agreeing("unit", &key).unwrap(), Vec::<String>::new());
    for path in [&older_file, &failed_file, &older_list, &failed_list] {
        assert!(path.is_file(), "{}", path.display());
    }
    assert_eq!(fs::read(&index_file).unwrap(), b"stale index");
    (repo, store, older, failed, key)
}

#[test]
fn a_disputing_platform_keeps_its_receipts_and_names_only_tests_a_pass_passed() {
    let (repo, store, older, failed, key) =
        failure_beside_pass(&["t::old"], "t::old\n", &crate::platform::current_platform());
    let candidates = store.receipts("unit");
    assert!(answer_on_platform(&candidates, &key, &CheckRules::default(), &current_platform()).answer.is_none());
    let dispute = dispute_for_check(&candidates, &key, &CheckRules::default()).unwrap_or_else(|| panic!("no dispute"));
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
    let current = crate::platform::current_platform();
    let other = if current == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" };
    let (_repo, store, _older, failed, key) =
        failure_beside_pass(&["t::flaky", "t::other"], "t::flaky\nt::other\n", other);
    let candidates = store.receipts("unit");
    let answer = answer_on_platform(&candidates, &key, &CheckRules::default(), &current_platform()).answer.unwrap_or_else(|| panic!("no answer"));
    assert_eq!(
        (answer.receipt.id.as_str(), answer.receipt.platform.as_str()),
        (failed.receipt.id.as_str(), other)
    );
    assert!(dispute_for_check(&candidates, &key, &CheckRules::default()).is_none());
}

#[test]
fn a_local_store_removes_nothing_a_shared_one_would() {
    let current = current_platform();
    let rows =
        [("local", ReceiptsMode::Local { ccjin: "0.5.8".into() }, false), ("shared", ReceiptsMode::Shared, true)];
    for (case, mode, removed) in rows {
        let repo = TempDir::new().unwrap();
        let (older, _) = test_receipt("unit", &current, 1, Verdict::Proven, &["t::old"]);
        let (newer, names) = test_receipt("unit", &current, 3, Verdict::Proven, &["t::new"]);
        let newer = seal_receipt_built(newer.receipt, BUILD);
        publish_fixture(&mut open_store(repo.path()).unwrap(), &newer, &names, RunScope::Whole, b"", &json!({}))
            .unwrap();
        let older_file = repo.path().join(format!("validation/jin/unit/{}.json", older.receipt.id));
        fs::write(&older_file, &older.text).unwrap();
        let mut store = open_store_mode(repo.path(), mode).unwrap();
        let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };

        let expected = if removed { vec![older.receipt.id.clone()] } else { vec![] };
        assert_eq!(store.remove_agreeing("unit", &key).unwrap(), expected, "{case}");
        assert_eq!(older_file.exists(), !removed, "{case}");
    }
}
