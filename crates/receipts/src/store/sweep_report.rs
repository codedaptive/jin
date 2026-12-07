//! `Store::sweep_report`: the store's old logs and old moved results files removed, with what could not be
//! (spec s6 `ccjin clean`).
//!
//! No sibling unit tests: it lists and removes real files, which a unit test may not. Its decisions are
//! `old_enough`'s, `moved_at_ms`'s and `is_log_name`'s, each with its own tests; it is proved by
//! `tests/zone/store_sweep.rs` and `tests/zone/store_sweep_report.rs`.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use super::layout::{LOGS, MOVED_RESULTS};
use super::{is_log_name, moved_at_ms, old_enough, Store, SweepFailure, Swept};

impl Store {
    /// Removes from `.jin/` what is older than `max_age_ms` at `now_ms`, as `old_enough` judges it, and nothing else
    /// (spec s7, evidence outlives cleanup). `now_ms` is a value in ms since the Unix epoch (cli passes
    /// `receipts::now_ms()`), and the call is safe to repeat:
    /// - each `logs/<id>.log` that is a regular file, `id` a receipt id's form, by its modified time; a time that
    ///   cannot be read, or one before the epoch, keeps it;
    /// - each folder of `moved-results/` whose name gives a move time (`moved_at_ms`), by that time: every entry in
    ///   it that is not a folder (a link goes as the link), then the folder itself when every one of those went and
    ///   it held no folder.
    ///
    /// A symlink inside them is never followed. Results, receipts, the index, marks, the `.gitignore` and the shared
    /// directory are never touched. It takes no lock: a run only adds new logs and new folders, never old ones.
    ///
    /// Failed, each with its path and the error's text: a removal that errors (a log, a moved file, an emptied
    /// moved folder), and a folder that exists but cannot be listed or holds an entry that cannot be read (`logs`,
    /// `moved-results`, `moved-results/<folder>`; a folder that cannot be listed is not removed). A missing folder,
    /// an unreadable modified time, any other name and a moved folder still holding a folder are kept and not
    /// failed. The rest of the sweep always runs after a failure.
    pub fn sweep_report(&self, max_age_ms: u64, now_ms: u64) -> Swept {
        let old = |at_ms: u64| old_enough(at_ms, now_ms, max_age_ms);
        let mut swept = Swept::default();
        for log in listing(&self.base.join(LOGS), LOGS, &mut swept.failed) {
            if is_log(&log) && modified_ms(&log).is_some_and(old) {
                note(&mut swept, format!("{LOGS}/{}", name(&log)), fs::remove_file(&log));
            }
        }
        for folder in listing(&self.base.join(MOVED_RESULTS), MOVED_RESULTS, &mut swept.failed) {
            if fs::symlink_metadata(&folder).is_ok_and(|meta| meta.is_dir())
                && moved_at_ms(&name(&folder)).is_some_and(old)
            {
                empty_folder(&folder, &mut swept);
            }
        }
        swept
    }
}

/// Removes every entry of `folder` that is not a folder, then `folder` when it was listed whole, every removal
/// succeeded and it held no folder; each file and failure under `moved-results/<folder>`.
fn empty_folder(folder: &Path, swept: &mut Swept) {
    let rel = format!("{MOVED_RESULTS}/{}", name(folder));
    let failed_before = swept.failed.len();
    let mut emptied = true;
    for entry in listing(folder, &rel, &mut swept.failed) {
        if fs::symlink_metadata(&entry).is_ok_and(|meta| meta.is_dir()) {
            emptied = false;
        } else {
            emptied &= note(swept, format!("{rel}/{}", name(&entry)), fs::remove_file(&entry));
        }
    }
    if emptied && swept.failed.len() == failed_before {
        if let Err(error) = fs::remove_dir(folder) {
            swept.failed.push(failure(rel, &error));
        }
    }
}

/// The paths of `dir`'s entries in name order. A missing folder has none; a folder that cannot be listed, or one
/// holding entries that cannot be read, adds one failure at `rel` and gives the entries that were read.
fn listing(dir: &Path, rel: &str, failed: &mut Vec<SweepFailure>) -> Vec<PathBuf> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            failed.push(failure(rel.to_owned(), &error));
            return Vec::new();
        }
    };
    let mut paths = Vec::new();
    let mut first_error = None;
    for entry in entries {
        match entry {
            Ok(entry) => paths.push(entry.path()),
            Err(error) => {
                first_error.get_or_insert(error);
            }
        }
    }
    if let Some(error) = first_error {
        failed.push(failure(rel.to_owned(), &error));
    }
    paths.sort();
    paths
}

/// Lists `path` under removed when `removal` succeeded, else under failed; whether it succeeded.
fn note(swept: &mut Swept, path: String, removal: io::Result<()>) -> bool {
    match removal {
        Ok(()) => {
            swept.removed.push(path);
            true
        }
        Err(error) => {
            swept.failed.push(failure(path, &error));
            false
        }
    }
}

fn failure(path: String, error: &io::Error) -> SweepFailure {
    SweepFailure { path, why: error.to_string() }
}

/// Whether `path` is a regular file named `<id>.log` with `id` a receipt id's form.
fn is_log(path: &Path) -> bool {
    path.file_name().and_then(|name| name.to_str()).is_some_and(is_log_name)
        && fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file())
}

/// `path`'s modified time in ms since the Unix epoch; None when it cannot be read or is before the epoch.
fn modified_ms(path: &Path) -> Option<u64> {
    fs::symlink_metadata(path)
        .and_then(|meta| meta.modified())
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| u64::try_from(since.as_millis()).ok())
}

/// The last part of `path`, lossy for a name that is not UTF-8.
fn name(path: &Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}
