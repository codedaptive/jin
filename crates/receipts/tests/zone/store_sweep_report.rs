//! `Store::sweep_report`, the store side of `ccjin clean` (spec s6) when a removal fails: "could not finish" is never
//! a pass, so a file or folder the sweep cannot remove or list is listed under `failed` with why, never under
//! `removed`, and the rest of the sweep is still done. A moved folder whose file stays is kept, and only that file is
//! reported.
//! Unix only (the module is declared `#[cfg(unix)]` in main.rs): the removals and listings are made to fail by
//! setting folder modes; a user who can still write a read-only folder, root, skips the case with a reason written to
//! stderr. Every time is set by hand; no clock is read.

use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use receipts::{open_store, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::support::receipt;

const NOW: u64 = 2_000_000_000_000;
const MAX_AGE: u64 = 2_592_000_000; // 30 days
const OLD: u64 = 1_997_321_600_000; // NOW - 31 days

fn write_at(path: &Path, bytes: &[u8], at_ms: u64) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
    set_mtime(path, at_ms);
}

fn set_mtime(path: &Path, at_ms: u64) {
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(UNIX_EPOCH + Duration::from_millis(at_ms)).unwrap();
}

/// Puts the folders back to 0o755 when dropped, so the TempDir can be removed even after a failed assert.
struct Unlock(Vec<PathBuf>);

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
fn store_with_old_log(repo: &Path) -> (receipts::Store, String) {
    let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let id = sealed.receipt.id.clone();
    let mut store = open_store(repo).unwrap();
    store.publish(&sealed, &names, scope, b"log", &json!({})).unwrap();
    set_mtime(&repo.join(format!(".jin/logs/{id}.log")), OLD);
    (store, id)
}

/// Each failure's `why` is an OS error's text.
fn assert_os_errors(report: &receipts::Swept) {
    for failure in &report.failed {
        assert!(failure.why.contains("(os error"), "{} failed with {:?}", failure.path, failure.why);
    }
}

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

    assert_eq!(store.sweep(MAX_AGE, NOW), Vec::<String>::new());
}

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
