use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use receipts::{
    current_platform, key_of, open_store, seal_receipt, seal_receipt_built, Narrowing, RunScope, SealedReceipt, Store, Verdict,
};

use crate::directory::test_receipt;
use crate::store::{publish_fixture, test_reach_receipt};

/// A proven receipt of check `unit` on this platform with covered code `code` (its key's code).
fn of_code(started_ms: u64, code: &str, name: &str) -> (SealedReceipt, Vec<String>) {
    let (sealed, names) = test_receipt("unit", &current_platform(), started_ms, Verdict::Proven, &[name]);
    let mut receipt = sealed.receipt;
    receipt.code.before = code.into();
    receipt.code.after = code.into();
    (seal_receipt(receipt), names)
}

/// A validly build-signed proven receipt of check `unit` on `platform` with the test name `name`, published whole.
fn signed_whole(store: &mut Store, platform: &str, started_ms: u64, name: &str, results: &str) -> SealedReceipt {
    let (sealed, names) = test_receipt("unit", platform, started_ms, Verdict::Proven, &[name]);
    let sealed = seal_receipt_built(sealed.receipt, "build-one");
    publish_fixture(store, &sealed, &names, RunScope::Whole, b"", &json!([{ "name": results }])).unwrap().0
}

fn write_back(store: &mut Store, id: &str, parallel: bool, waits: &mut u32) -> bool {
    let narrowing = Narrowing::default();
    store
        .write_back_narrowed_locked_parallel(id, &narrowing, parallel, Duration::from_millis(10), &mut |_| *waits += 1)
        .unwrap()
}

/// Runs each row in its own thread, so a failing row does not hide the others, and names the rows that failed.
fn each_row<T: Send + 'static>(rows: Vec<(&'static str, T)>, run: fn(&'static str, T)) {
    let failed: Vec<_> = rows
        .into_iter()
        .filter_map(|(case, row)| std::thread::spawn(move || run(case, row)).join().is_err().then_some(case))
        .collect();
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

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
fn a_write_back_for_its_own_key_removes_an_older_other_key_receipt() {
    each_row(vec![
        ("parallel", (true, "same")),
        ("not parallel", (false, "same")),
        ("other code parallel", (true, "code")),
        ("other code not parallel", (false, "code")),
        ("other definition parallel", (true, "definition")),
        ("other definition not parallel", (false, "definition")),
    ], |case, (parallel, key_kind)| {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let a = signed_whole(&mut store, &current_platform(), 2, "t::a", "t::a");
        let (older, names) = of_code(1, "d1ff", "t::o");
        let (older, _) =
            publish_fixture(&mut store, &older, &names, RunScope::Whole, b"", &json!([{"name": "t::o"}])).unwrap();
        let other = if current_platform() == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" };
        let elsewhere = signed_whole(&mut store, other, 3, "t::c", "t::c");
        let (newer, _) = of_code(5, "e0e0", "t::n");
        let folder = repo.path().join("validation/jin/unit");
        fs::write(folder.join(format!("{}.json", newer.receipt.id)), &newer.text).unwrap();
        let list = |sealed: &SealedReceipt| folder.join(format!("tests-{}.txt", sealed.receipt.tests.list));
        assert!(!store.receipt(&a.receipt.id).unwrap().in_directory, "{case}: setup");
        assert!(list(&older).is_file(), "{case}: setup");

        let mut key = key_of(&a.receipt);
        match key_kind {
            "code" => key.code = "0ther".into(),
            "definition" => key.definition = "0ther".into(),
            _ => {}
        }
        let before = snapshot(&repo.path().join("validation/jin"));
        let written = store.write_back_narrowed_locked_parallel_for_key(
            &a.receipt.id, &key, &Narrowing::default(), parallel, Duration::from_millis(10), &mut |_| {},
        ).unwrap();
        assert_eq!(written, key_kind == "same", "{case}");
        if key_kind != "same" {
            assert_eq!(snapshot(&repo.path().join("validation/jin")), before, "{case}");
            assert!(!store.lock_path().exists(), "{case}: lock");
            return;
        }

        assert_eq!(fs::read(folder.join(format!("{}.json", a.receipt.id))).unwrap(), a.text.as_bytes(), "{case}");
        assert_eq!(fs::read(list(&a)).unwrap(), b"t::a\n", "{case}: list");
        assert!(!folder.join(format!("{}.json", older.receipt.id)).exists(), "{case}: older other-key receipt");
        assert!(!list(&older).exists(), "{case}: older other-key list");
        assert!(folder.join(format!("{}.json", newer.receipt.id)).is_file(), "{case}: newer other-key receipt");
        let elsewhere_file = folder.join(format!("{}.json", elsewhere.receipt.id));
        assert_eq!(fs::read(elsewhere_file).unwrap(), elsewhere.text.as_bytes(), "{case}: another platform");
        assert!(list(&elsewhere).is_file(), "{case}: another platform's list");
        assert!(store.receipt(&a.receipt.id).unwrap().in_directory, "{case}");
        assert_eq!(store.lock_path().exists(), !parallel, "{case}: folder lock");
    });
}

#[test]
fn a_folder_in_the_index_lock_place_leaves_the_write_back_as_it_would_be() {
    each_row(vec![("parallel", true), ("not parallel", false)], |case, parallel| {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let a = signed_whole(&mut store, &current_platform(), 2, "t::a", "t::a");
        let (other, names) = of_code(1, "d1ff", "t::o");
        publish_fixture(&mut store, &other, &names, RunScope::Whole, b"", &json!([{"name": "t::o"}])).unwrap();
        let receipt = repo.path().join(format!("validation/jin/unit/{}.json", a.receipt.id));
        assert!(!store.receipt(&a.receipt.id).unwrap().in_directory, "{case}: setup");
        assert!(!receipt.exists(), "{case}: setup");
        let index = repo.path().join(".jin/index.json");
        let before = fs::read(&index).unwrap();
        let lock = repo.path().join(".jin/index.lock");
        fs::remove_file(&lock).unwrap();
        fs::create_dir(lock).unwrap();

        assert!(write_back(&mut store, &a.receipt.id, parallel, &mut 0), "{case}");

        assert_eq!(fs::read(receipt).unwrap(), a.text.as_bytes(), "{case}");
        assert_eq!(fs::read(index).unwrap(), before, "{case}");
        assert!(store.receipt(&a.receipt.id).is_some_and(|stored| stored.in_directory), "{case}");
    });
}

#[test]
fn unreadable_names_take_no_lock() {
    each_row(vec![("results absent", "t::a"), ("names do not hash", "t::other")], |case, results| {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let a = signed_whole(&mut store, &current_platform(), 1, "t::a", results);
        let (b, names) = of_code(2, "d1ff", "t::b");
        publish_fixture(&mut store, &b, &names, RunScope::Whole, b"", &json!([{"name": "t::b"}])).unwrap();
        if results == "t::a" {
            fs::remove_file(repo.path().join(".jin/results").join(format!("{}.json", a.receipt.id))).unwrap();
        }
        assert!(!store.receipt(&a.receipt.id).unwrap().in_directory, "{case}: setup");
        let directory = repo.path().join("validation/jin");
        let index = repo.path().join(".jin/index.json");
        let before = snapshot(&directory);
        let index_before = fs::read(&index).unwrap();
        let mut waits = 0;

        assert!(!write_back(&mut store, &a.receipt.id, false, &mut waits), "{case}");

        assert!(!store.lock_path().exists(), "{case}: lock file was created");
        assert_eq!(waits, 0, "{case}");
        assert_eq!(snapshot(&directory), before, "{case}");
        assert_eq!(fs::read(index).unwrap(), index_before, "{case}");
    });
}

#[test]
fn a_shared_or_unknown_id_writes_nothing() {
    each_row(vec![("already shared", true), ("unknown id", false)], |case, known| {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let a = signed_whole(&mut store, &current_platform(), 1, "t::a", "t::a");
        let id = if known { a.receipt.id } else { "ffffffffffffffff".into() };
        let directory = repo.path().join("validation/jin");
        let index = repo.path().join(".jin/index.json");
        let before = snapshot(&directory);
        let index_before = fs::read(&index).unwrap();

        assert_eq!(write_back(&mut store, &id, false, &mut 0), known, "{case}");

        assert_eq!(snapshot(&directory), before, "{case}");
        assert_eq!(fs::read(index).unwrap(), index_before, "{case}");
        assert!(!store.lock_path().exists(), "{case}: lock");
    });
}

/// What a store-only row publishes: a plain receipt or a reach receipt with `only` names.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Plain,
    Only,
}

#[test]
fn store_only_kinds_are_not_written() {
    // Each row: case, (the scope published, its verdict, the kind of receipt, the scope the store keeps it with).
    let rows = vec![
        ("failed", (RunScope::Failed, Verdict::Proven, Kind::Plain, RunScope::Failed)),
        ("no check file", (RunScope::NoCheckFile, Verdict::Proven, Kind::Plain, RunScope::NoCheckFile)),
        ("reproduce", (RunScope::Reproduce, Verdict::Proven, Kind::Plain, RunScope::Reproduce)),
        ("not available", (RunScope::Whole, Verdict::NotAvailable, Kind::Plain, RunScope::Whole)),
        ("an only receipt", (RunScope::Reach, Verdict::Proven, Kind::Only, RunScope::Only)),
    ];
    each_row(rows, |case, (scope, verdict, kind, kept)| {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (plain, names) = test_receipt("unit", &current_platform(), 1, verdict, &["t::a"]);
        let receipt = match kind {
            Kind::Plain => plain.receipt,
            Kind::Only => {
                // A validly build-signed base, so the default narrowing admits the reach receipt.
                let base = seal_receipt_built(plain.receipt.clone(), "base-build").receipt;
                let mut reach = test_reach_receipt(&plain, "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0").receipt;
                reach.reach.as_mut().unwrap().base_receipt = serde_json::to_value(&base).unwrap();
                reach.only = Some(vec!["t::a".into()]);
                reach
            }
        };
        let sealed = seal_receipt_built(receipt, "build-one");
        let (sealed, _) = publish_fixture(&mut store, &sealed, &names, scope, b"", &json!([{"name": "t::a"}])).unwrap();
        let id = &sealed.receipt.id;
        let file = repo.path().join(format!("validation/jin/unit/{id}.json"));
        let stored = store.receipt(id).unwrap();
        assert_eq!((stored.scope, stored.in_directory), (kept, false), "{case}: setup");
        let validation = repo.path().join("validation");
        let before = validation.exists().then(|| snapshot(&validation));

        assert!(!write_back(&mut store, id, false, &mut 0), "{case}");

        assert!(!file.exists(), "{case}: written");
        assert_eq!(validation.exists().then(|| snapshot(&validation)), before, "{case}: directory");
        assert!(!store.lock_path().exists(), "{case}: lock");
    });
}
