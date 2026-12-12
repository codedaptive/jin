pub use super::moved_results::MOVED_RESULTS;
pub use super::store_dir::STORE_DIR;
pub use super::tmp_dir::TMP_DIR;
/// The store's `.gitignore`: it ignores everything in the store, itself included, so the repository's own
/// ignore file is never touched.
pub(super) const GITIGNORE: &str = ".gitignore";
pub(super) const GITIGNORE_TEXT: &str = "*\n";
pub(super) use super::tmp_dir::TMP_DIR as TMP;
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
pub(super) const TIMES_SUFFIX: &str = "times.json";
