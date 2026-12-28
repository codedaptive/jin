use crate::{during_look, enclosing::enclosing, MissingStore};
use cjin_rows::{Row, ABSENT, LIST, STAT, WT};
use cjin_store::{Newest, Paths, RegistrationIndex, StoredInventory};

pub(crate) fn gone_files(
    current: &dyn Fn(&Row) -> String, db: &MissingStore, stored: &[StoredInventory],
) -> Vec<(String, String)> {
    during_look(|| {
        let mut lines = Vec::new();
        for inventory in stored {
            inventory_lines(current, db, inventory, &mut lines);
        }
        lines
    })
}

fn listed_readers(
    listed: &[String], latest: &std::collections::HashMap<String, Newest>,
    readers: std::collections::BTreeSet<(String, String)>,
) -> Vec<String> {
    let usable = readers.into_iter().filter_map(|(test, key)| {
        let Newest::Usable(newest) = latest.get(&test)? else { return None };
        (listed.contains(&test) && *newest == key).then_some(test)
    });
    let unusable = listed.iter().filter(|test| matches!(latest.get(*test), Some(Newest::Unusable(_))));
    usable.chain(unusable.cloned()).collect()
}

fn inventory_lines(
    current: &dyn Fn(&Row) -> String, db: &MissingStore, inventory: &StoredInventory,
    lines: &mut Vec<(String, String)>,
) {
    let listed: Vec<_> = inventory.tests.iter().chain(&inventory.ignored).cloned().collect();
    let mut keys = None;
    for row in inventory.rows.iter().filter(|r| r.kind == WT && r.hash != ABSENT) {
        if current(&Row::new(STAT, &row.name, "")) != ABSENT {
            continue;
        }
        let latest = keys.get_or_insert_with(|| db.latest_keys(&listed).unwrap_or_default());
        let mut readers = db.tests_for_paths(&row.name, None).unwrap_or_default();
        for folder in enclosing(&row.name) {
            readers.extend(db.readers(LIST, if folder.is_empty() { "." } else { &folder }).unwrap_or_default());
        }
        let tests = if db.unusable() {
            listed.clone()
        } else {
            listed_readers(&listed, latest, readers)
        };
        for test in tests {
            let line = format!("{test} tests {}, which no longer exists. Delete the test or point it at the new file.", row.name);
            if !lines.iter().any(|(_, seen)| seen == &line) {
                lines.push((test, line));
            }
        }
    }
}
