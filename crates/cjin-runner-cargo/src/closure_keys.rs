use super::compilation::Compilation;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn closure_keys(message: &Value, units: &[Compilation], links: Option<&BTreeSet<String>>, top: &Path,
    target: &Path) -> Result<Vec<String>, String> {
    super::closure::closure(message, units, links).into_iter()
        .map(|i| super::key::key(&units[i].message, top, target))
        .collect()
}

#[cfg(test)]
#[path = "closure_keys_tests.rs"]
mod tests;
