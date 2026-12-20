use serde_json::Value;
use std::collections::BTreeSet;

pub(super) fn off_by_default(package: &Value) -> (BTreeSet<String>, Vec<String>) {
    let features = &package["features"];
    let mut on = BTreeSet::new();
    let mut pending: Vec<&str> = vec!["default"];
    while let Some(feature) = pending.pop() {
        if !on.insert(feature.to_string()) {
            continue;
        }
        pending.extend(features[feature].as_array().into_iter().flatten().filter_map(Value::as_str));
    }
    let mut keys = BTreeSet::new();
    let mut names = BTreeSet::new();
    for target in package["targets"].as_array().into_iter().flatten().filter(|target| {
        target["required-features"].as_array().is_some_and(|needed| {
            needed.iter().filter_map(Value::as_str).any(|feature| !on.contains(feature))
        })
    }) {
        let (Some(kind), Some(name)) = (super::build_cargo::harness_kind(target), target["name"].as_str()) else {
            continue;
        };
        keys.insert(format!("{kind}/{name}"));
        if let (true, Some(package)) = (cargo_test_runs(target), package["name"].as_str()) {
            names.insert(format!("{package}::{name}"));
        }
    }
    (keys, names.into_iter().collect())
}

pub(super) fn cargo_test_runs(target: &Value) -> bool {
    target["test"].as_bool() != Some(false)
}

#[cfg(test)]
#[path = "off_by_default_tests.rs"]
mod tests;
