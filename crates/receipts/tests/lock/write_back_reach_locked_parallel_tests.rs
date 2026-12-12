use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use receipts::{current_platform, key_of, open_store, seal_receipt, seal_receipt_built, Narrowing, RunScope, SealedReceipt, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::store::{publish_fixture, test_reach_receipt};

const BASE: &str = "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0";
const OTHER_BASE: &str = "b1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0";

fn reach(started: u64, base: &str) -> (SealedReceipt, Vec<String>) {
    let (plain, names) = test_receipt("unit", &current_platform(), started, Verdict::Proven, &["t::a"]);
    let signed_base = seal_receipt_built(plain.receipt.clone(), "base-build");
    let mut receipt = test_reach_receipt(&plain, base).receipt;
    receipt.reach.as_mut().unwrap().base_receipt = serde_json::to_value(&signed_base.receipt).unwrap();
    (seal_receipt_built(receipt, "build-one"), names)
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
fn write_back_reach_locked_parallel() {
    let rows = [
        ("matching base", BASE, None, "same", true),
        ("different requested base", OTHER_BASE, None, "same", false),
        ("newer other base reach", BASE, Some("other"), "same", true),
        ("newer same base reach", BASE, Some("same"), "same", false),
        ("newer whole", BASE, Some("whole"), "same", false),
        ("other code", BASE, None, "other", false),
        ("base receipt key", BASE, None, "base", false),
    ];
    let mut failed = Vec::new();
    for (case, base, newer, key_kind, expected) in rows {
        for parallel in [false, true] {
            if std::thread::spawn(move || {
                let repo = TempDir::new().unwrap();
                let mut store = open_store(repo.path()).unwrap();
                let (target, names) = reach(2, BASE);
                let base_receipt = &target.receipt.reach.as_ref().unwrap().base_receipt;
                let base_key = key_of(&test_receipt("unit", &current_platform(), 2, Verdict::Proven, &["t::a"]).0.receipt);
                assert_eq!(base_receipt["code"]["before"], base_key.code, "{case}: base code");
                assert_eq!(base_receipt["check"]["definition_hash"], base_key.definition, "{case}: base definition");
                let target = if key_kind == "base" {
                    let mut receipt = target.receipt;
                    receipt.code.before = "d1fe".into();
                    receipt.code.after = "d1fe".into();
                    seal_receipt_built(receipt, "build-one")
                } else {
                    target
                };
                let (target, _) = publish_fixture(
                    &mut store, &target, &names, RunScope::Reach, b"", &json!([{"name": "t::a"}]),
                ).unwrap();
                let (other, names) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::a"]);
                let mut other = other.receipt;
                other.code.before = "d1ff".into();
                other.code.after = "d1ff".into();
                publish_fixture(&mut store, &seal_receipt(other), &names, RunScope::Whole, b"", &json!([{"name": "t::a"}])).unwrap();
                let stored = store.receipt(&target.receipt.id).unwrap();
                assert_eq!((stored.scope, stored.in_directory), (RunScope::Reach, false), "{case}: setup");
                let directory = repo.path().join("validation/jin");
                let folder = directory.join("unit");
                let file = folder.join(format!("{}.json", target.receipt.id));
                assert!(!file.exists(), "{case}: setup");
                if let Some(kind) = newer {
                    let newer = match kind {
                        "other" => reach(3, OTHER_BASE).0,
                        "same" => reach(3, BASE).0,
                        _ => {
                            let (plain, _) = test_receipt("unit", &current_platform(), 3, Verdict::Proven, &["t::a"]);
                            seal_receipt_built(plain.receipt, "build-one")
                        }
                    };
                    fs::write(folder.join(format!("{}.json", newer.receipt.id)), newer.text).unwrap();
                    store.refresh();
                }
                let before = snapshot(&directory);
                let mut key = key_of(&target.receipt);
                match key_kind {
                    "other" => key.code = "0ther".into(),
                    "base" => {
                        assert_ne!(key, base_key, "{case}: setup");
                        key = base_key;
                    }
                    _ => {}
                }
                let answer = store.write_back_reach_locked_parallel(
                    &target.receipt.id, &key, &Narrowing::default(), base, parallel, Duration::from_millis(10), &mut |_| {},
                ).unwrap();
                assert_eq!(answer, expected, "{case}, parallel={parallel}");
                if expected {
                    assert_eq!(fs::read(file).unwrap(), target.text.as_bytes(), "{case}");
                } else {
                    assert!(!file.exists(), "{case}");
                    assert_eq!(snapshot(&directory), before, "{case}");
                    if base == OTHER_BASE || key_kind != "same" {
                        assert!(!store.lock_path().exists(), "{case}: lock");
                    }
                }
            }).join().is_err() {
                failed.push((case, parallel));
            }
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
