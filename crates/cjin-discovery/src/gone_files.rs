use cjin_rows::{Row, ABSENT, WT};
use cjin_store::Store;

pub(super) fn gone_files(current: &dyn Fn(&Row) -> String, db: &dyn Store, stored: &[cjin_store::StoredInventory], error: String) -> String {
    let mut lines = Vec::new();
    for row in stored.iter().flat_map(|i| &i.rows).filter(|r| r.kind == WT && r.hash != ABSENT) {
        if current(row) != ABSENT {
            continue;
        }
        for (test, _) in db.tests_for_paths(&row.name, None).unwrap_or_default() {
            let line = format!("{test} tests {}, which no longer exists. Delete the test or point it at the new file.", row.name);
            if !lines.contains(&line) {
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
