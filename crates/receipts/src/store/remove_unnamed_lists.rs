use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::directory::{check_folder_names, is_json_file, sorted_entries, test_list_name};
use crate::receipt::{read_receipt_file, Receipt};

/// Removes each list `tests-<hash>.txt` in `check_id`'s folders under `parent` (`check_folder_names`: the hashed one
/// and the legacy one) that no receipt in any of those folders names: one set of named lists across both, so a list in
/// one folder named only by a receipt in the other is kept. A receipt held only in the store, not in the check's
/// directory folders, names no list here; that costs at most the next run's earlier-list comparison, never a wrong
/// answer (spec s7). A receipt names its list, its earlier list when it has one, and, for a reach receipt, the lists
/// its carried base receipt names in turn. A file that cannot be read as a receipt names no list, nor does a carried
/// base that does not read as a receipt. A missing folder has no entries.
pub(super) fn remove_unnamed_lists(parent: &Path, check_id: &str) -> io::Result<()> {
    let entries: Vec<PathBuf> = check_folder_names(check_id)
        .iter()
        .flat_map(|name| sorted_entries(&parent.join(name)))
        .collect();
    let mut named = BTreeSet::new();
    for receipt in entries
        .iter()
        .filter(|path| is_json_file(path))
        .filter_map(|path| read_receipt_file(path).ok())
    {
        add_named_lists(&receipt, &mut named);
    }
    for path in entries {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with("tests-") && name.ends_with(".txt") && !named.contains(name) {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}

/// Adds the file names of the lists `receipt` names to `named`, following a reach receipt's carried base.
fn add_named_lists(receipt: &Receipt, named: &mut BTreeSet<String>) {
    named.insert(test_list_name(&receipt.tests.list));
    if let Some(earlier) = &receipt.tests.earlier_list {
        named.insert(test_list_name(earlier));
    }
    if let Some(base) = receipt
        .reach
        .as_ref()
        .and_then(|reach| serde_json::from_value::<Receipt>(reach.base_receipt.clone()).ok())
    {
        add_named_lists(&base, named);
    }
}
