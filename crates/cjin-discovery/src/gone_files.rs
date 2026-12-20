use cjin_rows::{Row, ABSENT, UNCHECKED, WT};
use cjin_store::Store;
use std::collections::HashSet;

pub(crate) fn gone_files(current: &dyn Fn(&Row) -> String, db: &dyn Store, stored: &[cjin_store::StoredInventory], error: String) -> String {
    let mut checked = HashSet::new();
    let mut seen = HashSet::new();
    let mut lines = Vec::new();
    for row in stored.iter().flat_map(|i| &i.rows).filter(|r| r.kind == WT && r.hash != ABSENT) {
        if checked.contains(row.name.as_str()) {
            continue;
        }
        let now = current(row);
        if now != UNCHECKED {
            checked.insert(row.name.as_str());
        }
        if now != ABSENT {
            continue;
        }
        for (test, _) in crate::missing_store::look::during_look(|| db.tests_for_paths(&row.name, None)).unwrap_or_default() {
            let line = format!("{test} tests {}, which no longer exists. Delete the test or point it at the new file.", row.name);
            if seen.insert(line.clone()) {
                lines.push(line);
            }
        }
    }
    if lines.is_empty() {
        error
    } else {
        format!("1:{}\n{error}", lines.join("\n"))
    }
}

#[cfg(test)]
#[path = "gone_files_tests.rs"]
mod tests;
