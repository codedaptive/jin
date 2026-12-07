//! `Store::sweep`, the store side of `ccjin clean` (spec s6), which returns `Store::sweep_report`'s removed list: old
//! run logs named by a receipt id and old moved results files go; a log under another name, a folder inside a moved
//! folder, and everything else in `.jin/` and under `validation/jin/` is kept, whatever its age (s7, "Evidence
//! outlives cleanup"). Every time is set by hand; no clock is read.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use receipts::{open_store, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::support::receipt;

const NOW: u64 = 2_000_000_000_000;
const MAX_AGE: u64 = 2_592_000_000; // 30 days
const OLD: u64 = 1_997_321_600_000; // NOW - 31 days
const NEW: u64 = 1_999_913_600_000; // NOW - 1 day

fn write_at(path: &Path, bytes: &[u8], at_ms: u64) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
    set_mtime(path, at_ms);
}

fn set_mtime(path: &Path, at_ms: u64) {
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(UNIX_EPOCH + Duration::from_millis(at_ms)).unwrap();
}

/// Every file under `dir`, with its bytes.
fn files_under(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                found.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    found
}

#[test]
fn sweep_removes_only_old_logs_and_old_moved_results() {
    let repo = TempDir::new().unwrap();
    let jin = repo.path().join(".jin");
    let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let id = sealed.receipt.id.clone();
    assert!(id.len() == 16 && id.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')), "receipt id {id} is not 16 lowercase hex");
    let mut store = open_store(repo.path()).unwrap();
    store.publish(&sealed, &names, scope, b"log", &json!({})).unwrap();

    let shared = repo.path().join("validation/jin");
    let shared_before = files_under(&shared);
    assert!(shared_before.keys().any(|p| p.file_name().unwrap().to_string_lossy().starts_with("tests-")));
    for path in shared_before.keys() {
        set_mtime(path, OLD);
    }

    set_mtime(&jin.join(format!("logs/{id}.log")), OLD);
    set_mtime(&jin.join(format!("results/{id}.json")), OLD);
    write_at(&jin.join("logs/0123456789abcdef.log"), b"new log", NEW);
    write_at(&jin.join("logs/notes.txt"), b"notes", OLD);
    write_at(&jin.join("logs/stray.log"), b"stray", OLD);
    write_at(&jin.join("moved-results/.gitignore"), b"*\n", OLD);
    write_at(&jin.join(format!("moved-results/{OLD}/report.xml")), b"old", OLD);
    write_at(&jin.join(format!("moved-results/{OLD}-1/report.xml")), b"old second", OLD);
    write_at(&jin.join(format!("moved-results/{OLD}-2/old.xml")), b"old third", OLD);
    write_at(&jin.join(format!("moved-results/{OLD}-2/sub/keep.txt")), b"in a sub folder", OLD);
    write_at(&jin.join(format!("moved-results/{NEW}/report.xml")), b"new", OLD);
    write_at(&jin.join("moved-results/not-a-time/report.xml"), b"unparsed", OLD);
    write_at(&jin.join("moved-results/0/report.xml"), b"zero", OLD);
    let jin_before = files_under(&jin);

    let expected = vec![
        format!("logs/{id}.log"),
        "moved-results/1997321600000/report.xml".to_string(),
        "moved-results/1997321600000-1/report.xml".to_string(),
        "moved-results/1997321600000-2/old.xml".to_string(),
    ];
    assert_eq!(store.sweep(MAX_AGE, NOW), expected);

    for gone in &expected {
        assert!(!jin.join(gone).exists(), "{gone} still exists");
    }
    assert!(!jin.join("moved-results/1997321600000").exists());
    assert!(!jin.join("moved-results/1997321600000-1").exists());
    assert!(jin.join("moved-results/1997321600000-2").exists());
    let mut kept = jin_before;
    for gone in &expected {
        kept.remove(&jin.join(gone));
    }
    assert!(kept.contains_key(&jin.join("logs/0123456789abcdef.log")));
    assert!(kept.contains_key(&jin.join("logs/stray.log")));
    assert!(kept.contains_key(&jin.join("moved-results/1997321600000-2/sub/keep.txt")));
    assert!(kept.contains_key(&jin.join(format!("results/{id}.json"))));
    assert!(kept.contains_key(&jin.join("moved-results/1999913600000/report.xml")));
    assert_eq!(files_under(&jin), kept);
    assert_eq!(files_under(&shared), shared_before);

    assert_eq!(store.sweep(MAX_AGE, NOW), Vec::<String>::new());
}
