use serde_json::Value;
use std::collections::BTreeSet;

pub(super) fn off_by_default(package: &Value) -> BTreeSet<String> {
    let features = &package["features"];
    let mut on = BTreeSet::new();
    let mut pending: Vec<&str> = vec!["default"];
    while let Some(feature) = pending.pop() {
        if !on.insert(feature.to_string()) {
            continue;
        }
        pending.extend(features[feature].as_array().into_iter().flatten().filter_map(Value::as_str));
    }
    package["targets"].as_array().into_iter().flatten().filter(|target| {
        target["required-features"].as_array().is_some_and(|needed| {
            needed.iter().filter_map(Value::as_str).any(|feature| !on.contains(feature))
        })
    }).filter_map(|target| {
        let kind = super::build_cargo::harness_kind(target)?;
        Some(format!("{kind}/{}", target["name"].as_str()?))
    }).collect()
}

#[cfg(test)]
#[path = "off_by_default_tests.rs"]
mod tests;
