use std::path::{Path, PathBuf};

use crate::directory::{check_folder_names, is_json_file, sorted_entries};
use crate::receipt::read_receipt_file;

use super::named_lists;

/// Every entry `tests-<hash>.txt` in `check_id`'s folders under `parent` (`check_folder_names`: the hashed one and the
/// legacy one) that no receipt file in any of those folders names (`named_lists`): one set of named lists across
/// both, so a list in one folder named only by a receipt in the other is not here. Entries are matched by name
/// alone, folder by folder in `sorted_entries` order. The receipts are read from their files, never from the store's
/// index: after a pull the index can be stale, and an index naming too little would mark a pulled receipt's list
/// as unnamed. A file that cannot be read as a receipt names no list. A missing folder has no entries.
pub(super) fn unnamed_lists(parent: &Path, check_id: &str) -> Vec<PathBuf> {
    let entries: Vec<PathBuf> =
        check_folder_names(check_id).iter().flat_map(|name| sorted_entries(&parent.join(name))).collect();
    let receipts: Vec<_> =
        entries.iter().filter(|path| is_json_file(path)).filter_map(|path| read_receipt_file(path).ok()).collect();
    let named = named_lists(&receipts);
    entries
        .into_iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("tests-") && name.ends_with(".txt") && !named.contains(name))
        })
        .collect()
}
