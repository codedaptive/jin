use crate::missing_store::look::during_look;
use cjin_rows::{Row, ABSENT, UNCHECKED, WT};
use cjin_store::Store;
use std::collections::{BTreeSet, HashMap, HashSet};

pub(crate) fn gone_files(current: &dyn Fn(&Row) -> String, db: &dyn Store, stored: &[cjin_store::StoredInventory], error: String) -> String {
    let listed: HashSet<&str> = stored.iter().flat_map(|i| i.tests.iter().chain(&i.ignored)).map(String::as_str).collect();
    let mut newest: HashMap<String, Option<String>> = HashMap::new();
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
        let readers: BTreeSet<(String, String)> = during_look(|| db.tests_for_paths(&row.name, None)).unwrap_or_default()
            .into_iter().filter(|(test, _)| listed.contains(test.as_str())).collect();
        let unasked: Vec<String> = readers.iter().map(|(test, _)| test.clone())
            .filter(|test| !newest.contains_key(test)).collect::<BTreeSet<_>>().into_iter().collect();
        if !unasked.is_empty() {
            let found = during_look(|| db.latest_keys(&unasked)).unwrap_or_default();
            for test in unasked {
                let key = found.get(&test).and_then(|n| n.usable()).map(str::to_owned);
                newest.insert(test, key);
            }
        }
        for (test, key) in readers {
            if newest[&test].as_ref().is_some_and(|latest| *latest != key) {
                continue;
            }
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
