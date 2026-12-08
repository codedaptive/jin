use std::fs;
use std::io;
use std::path::Path;

use crate::directory::{
    check_dir, directory_root, is_json_file, legacy_check_folder, sorted_entries, test_list_name, write_atomic,
};
use crate::receipt::{read_receipt_file, SealedReceipt};
use crate::test_names::test_list_text;

use super::remove_unnamed_lists;

/// Puts a shared receipt into its check's folder of the directory (spec s7) and returns the ids it replaced.
/// In order: the list `tests-<hash>.txt` if absent; `<id>.json`, the commit point; then the same check's other
/// receipts for the same platform removed, in the check's folder and in its `legacy_check_folder` when that is a
/// folder; then each list named by no remaining receipt in either folder removed from both. The receipt and its
/// list are written to the check's folder only. Files that are not receipts and receipts of other platforms are left as
/// they are. Called under the index lock (`hold_index_lock`), so one receipt set's write never interleaves another's.
pub(super) fn share_receipt(
    repo_root: &Path,
    tmp: &Path,
    sealed: &SealedReceipt,
    test_names: &[String],
) -> io::Result<Vec<String>> {
    let receipt = &sealed.receipt;
    let folder = check_dir(repo_root, &receipt.check.id);
    let list = folder.join(test_list_name(&receipt.tests.list));
    if !list.exists() {
        write_atomic(&list, test_list_text(test_names).as_bytes(), tmp)?;
    }
    write_atomic(&folder.join(format!("{}.json", receipt.id)), sealed.text.as_bytes(), tmp)?;
    let legacy = legacy_check_folder(&folder, &receipt.check.id).filter(|legacy| legacy.is_dir());
    let mut removed = Vec::new();
    for dir in std::iter::once(folder).chain(legacy) {
        for path in sorted_entries(&dir).iter().filter(|path| is_json_file(path)) {
            let Ok(other) = read_receipt_file(path) else {
                continue;
            };
            if other.id != receipt.id && other.check.id == receipt.check.id && other.platform == receipt.platform {
                fs::remove_file(path)?;
                removed.push(other.id);
            }
        }
    }
    remove_unnamed_lists(&directory_root(repo_root), &receipt.check.id)?;
    Ok(removed)
}
