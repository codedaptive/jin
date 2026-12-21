use cjin_rows::Row;
use cjin_store::{groups_for, Store};
use std::collections::BTreeMap;

pub(crate) fn stored_owners(store: &(dyn Store + Sync), tests: &[String]) -> Result<BTreeMap<String, String>, String> {
    if tests.is_empty() {
        return Ok(BTreeMap::new());
    }
    let regs = store.registrations_of(tests)?;
    let newest: Vec<(&String, &[Row])> = tests.iter().filter_map(|test| {
        let key = regs.latest_key.get(test)?.usable()?;
        Some((test, &**regs.by_test.get(test)?.get(key)?))
    }).collect();
    let groups = groups_for(store, newest.iter().flat_map(|(_, rows)| rows.iter()))?;
    Ok(newest.into_iter().filter_map(|(test, rows)| {
        let rows = cjin_diff::expand_groups(rows, &groups);
        let file = rows.iter().filter_map(Row::isolation_file).find(|file| !file.is_empty() && !file.ends_with('/'))?;
        Some((test.clone(), file.to_owned()))
    }).collect())
}
