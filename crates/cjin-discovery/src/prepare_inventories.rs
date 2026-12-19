use crate::matching_inventory;
use cjin_cases::RunnerConfig;
use cjin_rows::Row;
use cjin_store::{Store, StoredInventory};
use std::collections::HashMap;

pub(crate) fn prepare_inventories(
    configs: &[RunnerConfig],
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    db: &dyn Store,
) -> Result<HashMap<String, Option<StoredInventory>>, String> {
    let mut found_stored = HashMap::new();
    let mut to_build = Vec::new();
    for runner in configs {
        for root in runner.roots.iter().map(|r| &r.path) {
            let source = format!("{}:{root}", runner.name);
            let matching = matching_inventory(db, &source, current)?;
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    prebuild(&to_build);
    Ok(found_stored)
}
