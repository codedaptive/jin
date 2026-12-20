use super::build_cargo::harness_kind;
use std::collections::BTreeSet;

pub(super) fn package_targets(package: &serde_json::Value) -> BTreeSet<String> {
    package["targets"].as_array().into_iter().flatten().filter_map(|target| {
        let kind = harness_kind(target)?;
        let name = target["name"].as_str()?;
        Some(format!("{kind}/{name}"))
    }).collect()
}
