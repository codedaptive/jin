use std::fs;
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::key::ReceiptKey;
use crate::platform::current_platform;
use crate::receipt::{seal_receipt, RunScope, Verdict};
use crate::store::{open_store, publish_fixture};

use super::test_reach_receipt;

const BASE: &str = "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0";

/// Which write-back a row asks for: the reach one with a base and a key's code, or the whole one.
#[derive(Clone, Copy, Debug)]
enum Ask {
    Reach(&'static str, &'static str),
    Whole,
}

#[test]
fn an_only_receipt_scoped_reach_is_not_written_back() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (plain, names) = test_receipt("unit", &current_platform(), 2, Verdict::Proven, &["t::r"]);
    let mut reach = test_reach_receipt(&plain, BASE).receipt;
    reach.only = Some(vec!["t::r".into()]);
    let reach = seal_receipt(reach);
    let (reach, _) =
        publish_fixture(&mut store, &reach, &names, RunScope::Reach, b"", &json!([{"name": "t::r"}])).unwrap();
    let id = &reach.receipt.id;
    assert_eq!(store.receipt(id).unwrap().scope, RunScope::Only);

    fs::write(repo.path().join(format!(".jin/receipts/unit/{id}.scope")), "\"reach\"").unwrap();
    fs::remove_file(repo.path().join(".jin/index.json")).unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let stored = store.receipt(id).unwrap();
    assert_eq!((stored.scope, stored.in_directory), (RunScope::Reach, false));

    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    assert!(!store.write_back_reach_locked(id, BASE, &key, Duration::from_millis(10), &mut |_| {}).unwrap());
    assert!(!repo.path().join(".jin/lock").exists());
    assert!(!repo.path().join(format!("validation/jin/unit/{id}.json")).exists());
}

#[test]
fn writes_back_only_the_reach_receipt_of_the_base_and_key() {
    // Each row: case, whether the id asked is the reach receipt's (else the whole receipt's), the write-back asked,
    // whether it is written.
    let rows = [
        ("matching", true, Ask::Reach(BASE, "c0de"), true),
        ("other base", true, Ask::Reach("ffffffffffffffffffffffffffffffffffffffff", "c0de"), false),
        ("other key", true, Ask::Reach(BASE, "beef"), false),
        ("a whole receipt's id", false, Ask::Reach(BASE, "c0de"), false),
        ("a reach receipt on the whole path", true, Ask::Whole, false),
    ];
    let mut failures = Vec::new();
    for (case, reach_id, ask, written) in rows {
        let result = std::thread::spawn(move || {
            let repo = TempDir::new().unwrap();
            let mut store = open_store(repo.path()).unwrap();
            let current = current_platform();
            // A whole receipt and a reach receipt of the same key, then a whole receipt of other code, started before
            // them, that replaces both in the directory: the first two are left in the store only, and a write-back
            // of either replaces the third.
            let (whole, names) = test_receipt("unit", &current, 1, Verdict::Proven, &["t::a"]);
            let (whole, _) =
                publish_fixture(&mut store, &whole, &names, RunScope::Whole, b"", &json!([{"name": "t::a"}])).unwrap();
            let (plain, names) = test_receipt("unit", &current, 2, Verdict::Proven, &["t::r"]);
            let reach = test_reach_receipt(&plain, BASE);
            let (reach, _) =
                publish_fixture(&mut store, &reach, &names, RunScope::Reach, b"", &json!([{"name": "t::r"}])).unwrap();
            let (other, names) = test_receipt("unit", &current, 0, Verdict::Proven, &["t::o"]);
            let mut receipt = other.receipt;
            receipt.code.before = "d1ff".into();
            receipt.code.after = "d1ff".into();
            let other = seal_receipt(receipt);
            let (other, _) =
                publish_fixture(&mut store, &other, &names, RunScope::Whole, b"", &json!([{"name": "t::o"}])).unwrap();
            let id = if reach_id { reach.receipt.id.clone() } else { whole.receipt.id.clone() };
            let folder = repo.path().join("validation/jin/unit");
            assert!(!folder.join(format!("{id}.json")).exists(), "{case}: setup");
            assert!(!store.lock_path().exists(), "{case}: setup");

            let answer = match ask {
                Ask::Reach(base, code) => {
                    let key = ReceiptKey { code: code.into(), definition: "ab12".into() };
                    store.write_back_reach_locked(&id, base, &key, Duration::from_millis(10), &mut |_| {}).unwrap()
                }
                Ask::Whole => store.write_back_locked(&id, Duration::from_millis(10), &mut |_| {}).unwrap(),
            };

            assert_eq!(answer, written, "{case}");
            assert_eq!(store.lock_path().exists(), written, "{case}: lock taken");
            assert_eq!(folder.join(format!("{}.json", other.receipt.id)).exists(), !written, "{case}: other code");
            let shared = fs::read(folder.join(format!("{id}.json"))).ok();
            let kept = fs::read(repo.path().join(format!(".jin/receipts/unit/{id}.json"))).unwrap();
            assert_eq!(shared, written.then_some(kept), "{case}: directory copy");
            assert_eq!(store.receipt(&id).unwrap().in_directory, written, "{case}: index");
        })
        .join();
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

#[test]
fn a_reach_receipt_in_the_directory_answers_only_its_own_base_and_key() {
    // Each row: case, the base and key's code asked, the answer. The receipt is already in the directory, so no row
    // writes and none takes the lock.
    let rows = [
        ("matching", BASE, "c0de", true),
        ("other base", "ffffffffffffffffffffffffffffffffffffffff", "c0de", false),
        ("other key", BASE, "beef", false),
    ];
    let mut failures = Vec::new();
    for (case, base, code, answer) in rows {
        let result = std::thread::spawn(move || {
            let repo = TempDir::new().unwrap();
            let mut store = open_store(repo.path()).unwrap();
            let (plain, names) = test_receipt("unit", &current_platform(), 2, Verdict::Proven, &["t::r"]);
            let reach = test_reach_receipt(&plain, BASE);
            let (reach, _) =
                publish_fixture(&mut store, &reach, &names, RunScope::Reach, b"", &json!([{"name": "t::r"}])).unwrap();
            assert!(store.receipt(&reach.receipt.id).unwrap().in_directory, "{case}: setup");
            let key = ReceiptKey { code: code.into(), definition: "ab12".into() };
            let got = store
                .write_back_reach_locked(&reach.receipt.id, base, &key, Duration::from_millis(10), &mut |_| {})
                .unwrap();
            assert_eq!(got, answer, "{case}");
            assert!(!store.lock_path().exists(), "{case}: lock taken");
        })
        .join();
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
