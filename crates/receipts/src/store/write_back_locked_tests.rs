use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::platform::current_platform;
use crate::receipt::{seal_receipt, seal_receipt_built, RunScope, Verdict};
use crate::store::{open_store, publish_fixture};

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn visit(root: &Path, path: &Path, entries: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            let relative = path.strip_prefix(root).unwrap().to_path_buf();
            if path.is_dir() {
                entries.insert(relative, None);
                visit(root, &path, entries);
            } else {
                entries.insert(relative, Some(fs::read(path).unwrap()));
            }
        }
    }
    let mut entries = BTreeMap::new();
    visit(root, root, &mut entries);
    entries
}

#[test]
fn writes_back_and_replaces_older_other_code_of_the_same_platform() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let current = current_platform();
    let other = if current == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" };
    let (a, names) = test_receipt("unit", &current, 2, Verdict::Proven, &["t::a"]);
    let (a, _) = publish_fixture(&mut store, &a, &names, RunScope::Whole, b"", &json!([{"name": "t::a"}])).unwrap();
    // Of other code and started before `a`: its whole run replaces `a`, and `a`'s write-back replaces it.
    let (b, names) = test_receipt("unit", &current, 1, Verdict::Proven, &["t::b"]);
    let mut receipt = b.receipt;
    receipt.code.before = "d1ff".into();
    receipt.code.after = "d1ff".into();
    let b = seal_receipt(receipt);
    let (b, _) = publish_fixture(&mut store, &b, &names, RunScope::Whole, b"", &json!([{"name": "t::b"}])).unwrap();
    let (c, names) = test_receipt("unit", other, 3, Verdict::Proven, &["t::c"]);
    let (c, _) = publish_fixture(&mut store, &c, &names, RunScope::Whole, b"", &json!([{"name": "t::c"}])).unwrap();
    let folder = repo.path().join("validation/jin/unit");
    assert!(!store.receipt(&a.receipt.id).unwrap().in_directory);
    assert!(!folder.join(format!("tests-{}.txt", a.receipt.tests.list)).exists());
    assert!(folder.join(format!("{}.json", b.receipt.id)).is_file());
    assert!(folder.join(format!("tests-{}.txt", b.receipt.tests.list)).is_file());

    assert!(store.write_back_locked(&a.receipt.id, Duration::from_millis(10), &mut |_| {}).unwrap());

    assert_eq!(fs::read(folder.join(format!("{}.json", a.receipt.id))).unwrap(), a.text.as_bytes());
    assert_eq!(fs::read(folder.join(format!("tests-{}.txt", a.receipt.tests.list))).unwrap(), b"t::a\n");
    assert!(!folder.join(format!("{}.json", b.receipt.id)).exists());
    assert!(!folder.join(format!("tests-{}.txt", b.receipt.tests.list)).exists());
    assert_eq!(fs::read(folder.join(format!("{}.json", c.receipt.id))).unwrap(), c.text.as_bytes());
    assert!(folder.join(format!("tests-{}.txt", c.receipt.tests.list)).is_file());
    assert!(store.receipt(&a.receipt.id).unwrap().in_directory);
}

#[test]
fn unreadable_names_take_no_lock() {
    let mut failures = Vec::new();
    for (case, remove_results) in [("results absent", true), ("names do not hash", false)] {
        let result = std::thread::spawn(move || {
            let repo = TempDir::new().unwrap();
            let mut store = open_store(repo.path()).unwrap();
            let current = current_platform();
            let (a, names) = test_receipt("unit", &current, 1, Verdict::Proven, &["t::a"]);
            let results = if remove_results { json!([{"name": "t::a"}]) } else { json!([{"name": "t::other"}]) };
            let (a, _) = publish_fixture(&mut store, &a, &names, RunScope::Whole, b"", &results).unwrap();
            let (b, names) = test_receipt("unit", &current, 2, Verdict::Proven, &["t::b"]);
            let mut receipt = b.receipt;
            receipt.code.before = "d1ff".into();
            receipt.code.after = "d1ff".into();
            let b = seal_receipt(receipt);
            publish_fixture(&mut store, &b, &names, RunScope::Whole, b"", &json!([{"name": "t::b"}])).unwrap();
            if remove_results {
                fs::remove_file(repo.path().join(".jin/results").join(format!("{}.json", a.receipt.id))).unwrap();
            }
            assert!(!store.receipt(&a.receipt.id).unwrap().in_directory, "{case}: setup");
            let directory = repo.path().join("validation/jin");
            let index = repo.path().join(".jin/index.json");
            let before = snapshot(&directory);
            let index_before = fs::read(&index).unwrap();
            assert!(!store.lock_path().exists(), "{case}: setup");
            let mut waits = 0;

            assert!(
                !store.write_back_locked(&a.receipt.id, Duration::from_millis(10), &mut |_| waits += 1).unwrap(),
                "{case}"
            );

            assert!(!store.lock_path().exists(), "{case}: lock file was created");
            assert_eq!(waits, 0, "{case}");
            assert_eq!(snapshot(&directory), before, "{case}");
            assert_eq!(fs::read(index).unwrap(), index_before, "{case}");
        })
        .join();
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

#[test]
fn later_receipt_of_the_same_key_stands() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let current = current_platform();
    let (a, names) = test_receipt("unit", &current, 1, Verdict::Proven, &["t::a"]);
    let (a, _) = publish_fixture(&mut store, &a, &names, RunScope::Whole, b"", &json!([{"name": "t::a"}])).unwrap();
    // Validly signed, so its whole run removes the unsigned older `a`.
    let (b, names) = test_receipt("unit", &current, 2, Verdict::Proven, &["t::b"]);
    let b = seal_receipt_built(b.receipt, "build-one");
    let (b, _) = publish_fixture(&mut store, &b, &names, RunScope::Whole, b"", &json!([{"name": "t::b"}])).unwrap();
    let directory = repo.path().join("validation/jin");
    let folder = directory.join("unit");
    let index = repo.path().join(".jin/index.json");
    assert_ne!(a.receipt.id, b.receipt.id);
    assert!(!folder.join(format!("{}.json", a.receipt.id)).exists());
    assert!(folder.join(format!("{}.json", b.receipt.id)).is_file());
    let before = snapshot(&directory);
    let index_before = fs::read(&index).unwrap();

    assert!(!store.write_back_locked(&a.receipt.id, Duration::from_millis(10), &mut |_| {}).unwrap());

    assert_eq!(snapshot(&directory), before);
    assert_eq!(fs::read(index).unwrap(), index_before);
    assert!(folder.join(format!("{}.json", b.receipt.id)).is_file());
    assert!(!folder.join(format!("{}.json", a.receipt.id)).exists());
    assert!(!store.lock_path().exists());
}

#[test]
fn already_shared_receipt_writes_nothing() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (a, names) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::a"]);
    let (a, _) = publish_fixture(&mut store, &a, &names, RunScope::Whole, b"", &json!([{"name": "t::a"}])).unwrap();
    let directory = repo.path().join("validation/jin");
    let index = repo.path().join(".jin/index.json");
    let before = snapshot(&directory);
    let index_before = fs::read(&index).unwrap();

    assert!(store.write_back_locked(&a.receipt.id, Duration::from_millis(10), &mut |_| {}).unwrap());

    assert_eq!(snapshot(&directory), before);
    assert_eq!(fs::read(index).unwrap(), index_before);
    assert!(!store.lock_path().exists());
}

#[test]
fn store_only_kinds_are_not_written() {
    for (case, scope, verdict) in [
        ("failed", RunScope::Failed, Verdict::Proven),
        ("no check file", RunScope::NoCheckFile, Verdict::Proven),
        ("reproduce", RunScope::Reproduce, Verdict::Proven),
        ("not available", RunScope::Whole, Verdict::NotAvailable),
    ] {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (sealed, names) = test_receipt("unit", &current_platform(), 1, verdict, &["t::a"]);
        let (sealed, _) = publish_fixture(&mut store, &sealed, &names, scope, b"", &json!([{"name": "t::a"}])).unwrap();
        assert!(!repo.path().join("validation").exists(), "{case}: setup");

        assert!(
            !store.write_back_locked(&sealed.receipt.id, Duration::from_millis(10), &mut |_| {}).unwrap(),
            "{case}"
        );

        assert!(!repo.path().join("validation").exists(), "{case}");
    }
}

#[test]
fn unknown_id_is_not_written() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (a, names) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::a"]);
    publish_fixture(&mut store, &a, &names, RunScope::Whole, b"", &json!([{"name": "t::a"}])).unwrap();
    let directory = repo.path().join("validation/jin");
    let index = repo.path().join(".jin/index.json");
    let before = snapshot(&directory);
    let index_before = fs::read(&index).unwrap();

    assert!(!store.write_back_locked("ffffffffffffffff", Duration::from_millis(10), &mut |_| {}).unwrap());

    assert_eq!(snapshot(&directory), before);
    assert_eq!(fs::read(index).unwrap(), index_before);
}
