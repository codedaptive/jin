//! Where each part of the store lives (spec s7): `.jin/` at the top of the working folder, ignored by git
//! through its own `.gitignore`, holding the index, logs, results, local receipts, start marks and the earlier
//! results files moved out of a run's way (spec s10).

/// The store's folder at the top of the working folder.
pub const STORE_DIR: &str = ".jin";
/// The store's `.gitignore`: it ignores everything in the store, itself included, so the repository's own
/// ignore file is never touched.
pub(super) const GITIGNORE: &str = ".gitignore";
pub(super) const GITIGNORE_TEXT: &str = "*\n";
/// Temporary files of `write_atomic`, on the same filesystem as every target.
pub(super) const TMP: &str = "tmp";
/// `receipts/<check folder>/<id>.json`, the folder named by `check_folder_name`, each file beside `<id>.scope`
/// holding its run scope as JSON.
pub(super) const RECEIPTS: &str = "receipts";
pub(super) const SCOPE_EXTENSION: &str = "scope";
pub(super) const LOGS: &str = "logs";
pub(super) const RESULTS: &str = "results";
pub(super) const MARKS: &str = "marks";
/// The earlier results files moved out of a run's way (spec s10): one folder per move, named by the move time in ms
/// since the Unix epoch (`<millis>`, or `<millis>-<n>` when that name was taken), each holding the moved file under
/// its own name.
pub const MOVED_RESULTS: &str = "moved-results";
pub(super) const INDEX_FILE: &str = "index.json";
pub(super) const LOCK_FILE: &str = "lock";
