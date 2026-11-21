use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use crate::directory::{check_dir, is_json_file, sorted_entries, test_list_name, write_atomic};
use crate::receipt::{read_receipt_file, SealedReceipt};
use crate::test_names::test_list_text;

/// Puts a shared receipt into its check's folder of the directory (spec s7) and returns the ids it replaced.
/// In order: the list `tests-<hash>.txt` if absent; `<id>.json`, the commit point; then the same check's other
/// receipts for the same platform removed; then each list no remaining receipt names removed. Files that are not
/// receipts and receipts of other platforms are left as they are.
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
    let mut removed = Vec::new();
    let mut named_lists = BTreeSet::new();
    for path in sorted_entries(&folder).iter().filter(|path| is_json_file(path)) {
        let Ok(other) = read_receipt_file(path) else {
            continue;
        };
        if other.id != receipt.id && other.check.id == receipt.check.id && other.platform == receipt.platform {
            fs::remove_file(path)?;
            removed.push(other.id);
        } else {
            named_lists.insert(test_list_name(&other.tests.list));
        }
    }
    remove_unnamed_lists(&folder, &named_lists)?;
    Ok(removed)
}

fn remove_unnamed_lists(folder: &Path, named: &BTreeSet<String>) -> io::Result<()> {
    for path in sorted_entries(folder) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with("tests-") && name.ends_with(".txt") && !named.contains(name) {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}
