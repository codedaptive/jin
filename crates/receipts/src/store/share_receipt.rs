use std::fs;
use std::io;
use std::path::Path;

use crate::directory::{
    check_dir, directory_root, is_json_file, legacy_check_folder, sorted_entries, test_list_name, write_atomic,
};
use crate::build::signature_valid;
use crate::receipt::{key_of, read_receipt_file, Receipt, SealedReceipt};
use crate::test_names::test_list_text;

use super::remove_unnamed_lists;

/// Puts a shared receipt into its check's folder of the directory (spec s7) and returns the ids it removed.
/// In order: the list `tests-<hash>.txt` if absent; `<id>.json`, the commit point; then, in the check's folder and in
/// its `legacy_check_folder` when that is a folder, the same check's receipts for the same platform that `removes`
/// says go; then each list named by no remaining receipt in either folder removed from both. The receipt and its
/// list are written to the check's folder only. Files that are not receipts and receipts of other platforms are left as
/// they are. Called under the index lock (`hold_index_lock`) when it can be taken, so one receipt set's write never
/// interleaves another's.
/// `newer_stay` is false for a whole run and true for a write-back, which never removes a newer attempt (s7).
pub(super) fn share_receipt(
    repo_root: &Path,
    tmp: &Path,
    sealed: &SealedReceipt,
    test_names: &[String],
    newer_stay: bool,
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
            if other.id != receipt.id
                && other.check.id == receipt.check.id
                && other.platform == receipt.platform
                && removes(receipt, &other, newer_stay)
            {
                fs::remove_file(path)?;
                removed.push(other.id);
            }
        }
    }
    remove_unnamed_lists(&directory_root(repo_root), &receipt.check.id)?;
    Ok(removed)
}

/// Whether the new receipt removes `other`, a receipt of its check and platform (s7): one of another key when it
/// started first (by start time, then id, as `started_order`) or `newer_stay` is false; and an older unsigned or
/// mismatched one when the new one is validly signed. A validly signed receipt of the same key stays.
fn removes(new: &Receipt, other: &Receipt, newer_stay: bool) -> bool {
    let older = (other.time.started_ms, &other.id) < (new.time.started_ms, &new.id);
    (key_of(other) != key_of(new) && (older || !newer_stay))
        || (older && !signature_valid(other) && signature_valid(new))
}
