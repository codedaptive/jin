//! Where each part of the store lives (spec s7): `.jin/` at the top of the working folder, ignored by git
//! through its own `.gitignore`, holding the index, logs, results, local receipts, start marks, lock files and the earlier
//! results files moved out of a run's way (spec s10). The two public names, `STORE_DIR` and `MOVED_RESULTS`, live
//! in `store_dir.rs` and `moved_results.rs` and are re-exported here.

pub use super::moved_results::MOVED_RESULTS;
pub use super::store_dir::STORE_DIR;
/// The store's `.gitignore`: it ignores everything in the store, itself included, so the repository's own
/// ignore file is never touched.
pub(super) const GITIGNORE: &str = ".gitignore";
pub(super) const GITIGNORE_TEXT: &str = "*\n";
/// Temporary files of `write_atomic`, `write_atomic_with` and `Store::stage_log_path`. Every target (`.jin/` and
/// `validation/jin/`) sits under the repository's top, as `.jin/tmp` does, so the rename that puts a file in place stays on one filesystem, and so is atomic, unless one
/// of those folders is mounted apart.
pub(super) const TMP: &str = "tmp";
/// `receipts/<check folder>/<id>.json`, the folder named by `check_folder_name`, each file beside `<id>.scope`
/// holding its run scope as JSON.
pub(super) const RECEIPTS: &str = "receipts";
pub(super) const SCOPE_EXTENSION: &str = "scope";
pub(super) const LOGS: &str = "logs";
pub(super) const RESULTS: &str = "results";
pub(super) const DIGESTS: &str = "digests";
pub(super) const MARKS: &str = "marks";
pub(super) const INDEX_FILE: &str = "index.json";
pub(super) const LOCK_FILE: &str = "lock";
/// `locks/<check folder>`, one lock file per check (named by `check_folder_name`), taken by every run of that check.
pub(super) const LOCKS: &str = "locks";
/// The innermost lock, held around each index save and each receipt set's write to the directory.
pub(super) const INDEX_LOCK_FILE: &str = "index.lock";
