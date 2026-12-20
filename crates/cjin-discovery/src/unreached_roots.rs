use cjin_cases::RunnerConfig;
use cjin_store::StoredInventory;
use std::collections::HashMap;

pub(crate) fn unreached_roots(
    configs: &[RunnerConfig],
    found_stored: &HashMap<String, Option<StoredInventory>>,
) -> Vec<String> {
    configs.iter().flat_map(|runner| {
        runner.roots.iter().map(move |root| format!("{}:{}", runner.name, root.path))
    }).filter(|source| matches!(found_stored.get(source), Some(None))).collect()
}

#[cfg(test)]
#[path = "unreached_roots_tests.rs"]
mod tests;
