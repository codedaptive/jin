use crate::{matching_inventory, MissingStore};
use cjin_cases::RunnerConfig;
use cjin_rows::Row;
use cjin_store::StoredInventory;
use std::collections::HashMap;

type Stored = (HashMap<String, Option<StoredInventory>>, Vec<String>);

pub(crate) fn stored_listings(
    configs: &[RunnerConfig], current: &dyn Fn(&Row) -> String, db: &MissingStore<'_>,
) -> Result<Stored, String> {
    let mut found_stored = HashMap::new();
    let mut to_build = Vec::new();
    for runner in configs {
        for root in &runner.roots {
            let source = cjin_cases::source_key(&runner.name, &root.path);
            if root.failed.is_some() {
                found_stored.insert(source, None);
                continue;
            }
            let matching = matching_inventory(db, &source, current)?;
            if matching.is_none() && runner.kind == "cargo" {
                to_build.push(root.path.clone());
            }
            found_stored.insert(source, matching);
        }
    }
    Ok((found_stored, to_build))
}
