use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use crate::directory::{is_json_file, sorted_entries, test_list_name};
use crate::receipt::read_receipt_file;

/// Removes each list `tests-<hash>.txt` in a check's `folder` that no receipt in it names. A file that cannot be
/// read as a receipt names no list.
pub(super) fn remove_unnamed_lists(folder: &Path) -> io::Result<()> {
    let entries = sorted_entries(folder);
    let named: BTreeSet<String> = entries
        .iter()
        .filter(|path| is_json_file(path))
        .filter_map(|path| read_receipt_file(path).ok())
        .map(|receipt| test_list_name(&receipt.tests.list))
        .collect();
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
