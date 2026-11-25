//! Where each part of the store lives (spec s7): `.tensile/` at the top of the working folder, ignored by git
//! through its own `.gitignore`.

pub(super) const STORE_DIR: &str = ".tensile";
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
pub(super) const INDEX_FILE: &str = "index.json";
pub(super) const LOCK_FILE: &str = "lock";
