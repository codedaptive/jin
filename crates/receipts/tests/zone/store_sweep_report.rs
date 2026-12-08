//! `Store::sweep_report`, the store side of `ccjin clean` (spec s6): old run logs named by a receipt id and old moved
//! results files go; a log under another name, a folder inside a moved folder, and everything else in `.jin/` and
//! under `validation/jin/` is kept, whatever its age (s7, "Evidence outlives cleanup"). When a removal fails, "could
//! not finish" is never a pass: a file or folder the sweep cannot remove or list is listed under `failed` with why,
//! never under `removed`, and the rest of the sweep is still done. A moved folder whose file stays is kept, and only
//! that file is reported.
//! The failure cases are Unix only (each is `#[cfg(unix)]`): the removals and listings are made to fail by setting
//! folder modes; a user who can still write a read-only folder, root, skips the case with a reason written to stderr.
//! Every time is set by hand; no clock is read.

use std::collections::BTreeMap;
use std::fs::{self, File};
#[cfg(unix)]
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use receipts::{open_store, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;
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

/// Puts the folders back to 0o755 when dropped, so the TempDir can be removed even after a failed assert.
#[cfg(unix)]
struct Unlock(Vec<PathBuf>);

#[cfg(unix)]
impl Drop for Unlock {
    fn drop(&mut self) {
        for folder in &self.0 {
            let _ = fs::set_permissions(folder, fs::Permissions::from_mode(0o755));
        }
    }
}

/// Sets each folder to its mode; `None` (folders restored) when this user can still create a file in the read-only
/// folder `probe_in`, so nothing can be made to fail. The skip reason goes straight to stderr, which libtest does not
/// capture, so a skip does not pass silently.
#[cfg(unix)]
fn lock(modes: &[(PathBuf, u32)], probe_in: &Path) -> Option<Unlock> {
    let guard = Unlock(modes.iter().map(|(folder, _)| folder.clone()).collect());
    for (folder, mode) in modes {
        fs::set_permissions(folder, fs::Permissions::from_mode(*mode)).unwrap();
    }
    let probe = probe_in.join("probe");
    if File::create(&probe).is_ok() {
        fs::remove_file(&probe).unwrap();
        let _ = std::io::stderr()
            .write_all(b"skipped: this user can write a read-only folder (root), so nothing can be made to fail\n");
        return None;
    }
    Some(guard)
}

/// A store under `repo` with one published receipt whose log is OLD; the store and the receipt's id.
#[cfg(unix)]
fn store_with_old_log(repo: &Path) -> (receipts::Store, String) {
    let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let mut store = open_store(repo).unwrap();
    let (sealed, _) = publish_fixture(&mut store, &sealed, &names, scope, b"log", &json!({})).unwrap();
    let id = sealed.receipt.id;
    set_mtime(&repo.join(format!(".jin/logs/{id}.log")), OLD);
    (store, id)
}

/// Each failure's `why` is an OS error's text.
#[cfg(unix)]
fn assert_os_errors(report: &receipts::Swept) {
    for failure in &report.failed {
        assert!(failure.why.contains("(os error"), "{} failed with {:?}", failure.path, failure.why);
    }
}

#[test]
fn sweep_report_removes_only_old_logs_and_old_moved_results() {
    let repo = TempDir::new().unwrap();
    let jin = repo.path().join(".jin");
    let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, _) = publish_fixture(&mut store, &sealed, &names, scope, b"log", &json!({})).unwrap();
    let id = sealed.receipt.id;
    assert!(id.len() == 16 && id.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')), "receipt id {id} is not 16 lowercase hex");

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
    assert_eq!(store.sweep_report(MAX_AGE, NOW).removed, expected);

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

    assert_eq!(store.sweep_report(MAX_AGE, NOW).removed, Vec::<String>::new());
}

#[cfg(unix)]
#[test]
fn sweep_report_lists_what_it_could_not_remove() {
    let repo = TempDir::new().unwrap();
    let jin = repo.path().join(".jin");
    let (store, id) = store_with_old_log(repo.path());

    let log = jin.join(format!("logs/{id}.log"));
    let stuck = jin.join(format!("moved-results/{OLD}-1/report.xml"));
    write_at(&jin.join(format!("moved-results/{OLD}/report.xml")), b"old", OLD);
    write_at(&stuck, b"old second", OLD);

    let logs = jin.join("logs");
    let stuck_folder = stuck.parent().unwrap().to_path_buf();
    let Some(_held) = lock(&[(logs.clone(), 0o555), (stuck_folder, 0o555)], &logs) else {
        return;
    };

    let report = store.sweep_report(MAX_AGE, NOW);
    assert_eq!(report.removed, vec!["moved-results/1997321600000/report.xml".to_string()]);
    let failed: Vec<&str> = report.failed.iter().map(|f| f.path.as_str()).collect();
    let expected_failed = [format!("logs/{id}.log"), "moved-results/1997321600000-1/report.xml".to_string()];
    assert_eq!(failed, expected_failed.iter().map(String::as_str).collect::<Vec<_>>());
    assert_os_errors(&report);

    assert!(log.exists(), "the log that could not be removed is gone");
    assert!(stuck.exists(), "the moved file that could not be removed is gone");
    assert!(jin.join("moved-results/1997321600000-1").is_dir());
    assert!(!jin.join("moved-results/1997321600000").exists());

    assert_eq!(store.sweep_report(MAX_AGE, NOW).removed, Vec::<String>::new());
}

#[cfg(unix)]
#[test]
fn sweep_report_fails_an_unlistable_logs_folder_and_an_unremovable_emptied_folder_and_sweeps_the_rest() {
    let repo = TempDir::new().unwrap();
    let jin = repo.path().join(".jin");
    let (store, _id) = store_with_old_log(repo.path());
    write_at(&jin.join(format!("moved-results/{OLD}/report.xml")), b"old", OLD);

    let moved = jin.join("moved-results");
    let Some(_held) = lock(&[(jin.join("logs"), 0o000), (moved.clone(), 0o555)], &moved) else {
        return;
    };

    let report = store.sweep_report(MAX_AGE, NOW);
    assert_eq!(report.removed, vec!["moved-results/1997321600000/report.xml".to_string()]);
    let failed: Vec<&str> = report.failed.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(failed, vec!["logs", "moved-results/1997321600000"]);
    assert_os_errors(&report);

    let kept = fs::symlink_metadata(jin.join("moved-results/1997321600000"));
    assert!(kept.is_ok_and(|meta| meta.is_dir()), "the emptied folder that could not be removed is gone");
}
