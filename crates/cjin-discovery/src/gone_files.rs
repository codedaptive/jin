use cjin_rows::{Row, ABSENT, STAT, WT};
use cjin_store::Store;

pub(crate) fn gone_files(
    current: &dyn Fn(&Row) -> String, db: &dyn Store, stored: &[cjin_store::StoredInventory],
) -> Vec<(String, String)> {
    let mut lines = Vec::new();
    for row in stored.iter().flat_map(|i| &i.rows).filter(|r| r.kind == WT && r.hash != ABSENT) {
        if current(&Row::new(STAT, &row.name, "")) != ABSENT {
            continue;
        }
        for (test, _) in db.tests_for_paths(&row.name, None).unwrap_or_default() {
            let line = format!("{test} tests {}, which no longer exists. Delete the test or point it at the new file.", row.name);
            if !lines.iter().any(|(_, seen)| seen == &line) {
                lines.push((test, line));
            }
        }
    }
    lines
}
