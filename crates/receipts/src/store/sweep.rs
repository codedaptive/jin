//! `Store::sweep`: the store's old logs and old moved results files removed (spec s6 `ccjin clean`).
//!
//! No sibling unit tests: it lists and removes real files, which a unit test may not. Its decisions are
//! `old_enough`'s, `moved_at_ms`'s and `is_log_name`'s, each with its own tests; it is proved by
//! `tests/zone/store_sweep.rs`.

use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use super::layout::{LOGS, MOVED_RESULTS};
use super::{is_log_name, moved_at_ms, old_enough, Store};
use crate::directory::sorted_entries;

impl Store {
    /// Removes from `.jin/` what is older than `max_age_ms` at `now_ms`, as `old_enough` judges it, and nothing else
    /// (spec s7, evidence outlives cleanup). `now_ms` is a value in ms since the Unix epoch (cli passes
    /// `receipts::now_ms()`), and the call is safe to repeat:
    /// - each `logs/<id>.log` that is a regular file, `id` a receipt id's form, by its modified time; a time that
    ///   cannot be read, or one before the epoch, keeps it;
    /// - each folder of `moved-results/` whose name gives a move time (`moved_at_ms`), by that time: every entry in
    ///   it that is not a folder (a link goes as the link), then the folder itself once empty.
    ///
    /// A symlink is never followed. A removal that fails is skipped and not listed. Results, receipts, the index,
    /// marks, the `.gitignore` and the shared directory are never touched. It takes no lock: a run only adds new
    /// logs and new folders, never old ones. Returns the removed files' paths relative to `.jin/`, `/`-separated,
    /// the logs first and then the moved files, each in name order; an emptied folder is not listed.
    pub fn sweep(&self, max_age_ms: u64, now_ms: u64) -> Vec<String> {
        let old = |at_ms: u64| old_enough(at_ms, now_ms, max_age_ms);
        let mut removed = Vec::new();
        for log in sorted_entries(&self.base.join(LOGS)) {
            if is_log(&log) && modified_ms(&log).is_some_and(old) && fs::remove_file(&log).is_ok() {
                removed.push(format!("{LOGS}/{}", name(&log)));
            }
        }
        for folder in sorted_entries(&self.base.join(MOVED_RESULTS)) {
            if fs::symlink_metadata(&folder).is_ok_and(|meta| meta.is_dir())
                && moved_at_ms(&name(&folder)).is_some_and(old)
            {
                removed.extend(empty_folder(&folder).into_iter().map(|file| format!("{MOVED_RESULTS}/{file}")));
            }
        }
        removed
    }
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

/// Removes every entry of `folder` that is not a folder, then `folder` when that leaves it empty; the removed
/// files as `<folder>/<name>`.
fn empty_folder(folder: &Path) -> Vec<String> {
    let mut removed = Vec::new();
    for entry in sorted_entries(folder) {
        if !fs::symlink_metadata(&entry).is_ok_and(|meta| meta.is_dir()) && fs::remove_file(&entry).is_ok() {
            removed.push(format!("{}/{}", name(folder), name(&entry)));
        }
    }
    // A folder still holding anything stays.
    let _ = fs::remove_dir(folder);
    removed
}

/// The last part of `path`, lossy for a name that is not UTF-8.
fn name(path: &Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}
