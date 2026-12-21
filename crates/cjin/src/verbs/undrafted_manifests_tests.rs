use super::undrafted_manifests::undrafted_manifests;
use cjin_cases::{RunnerConfig, TestRoot, ZoneConfig};
use std::collections::BTreeSet;

fn runner(kind: &str, roots: &[&str]) -> RunnerConfig {
    RunnerConfig { name: kind.into(), kind: kind.into(), roots: roots.iter().map(|r| TestRoot::from(*r)).collect(), program: None }
}

#[test]
fn names_each_left_out_manifest_folder_a_runner_reaches_and_no_drafted_zone_holds() {
    let runners = [runner("cargo", &["."]), runner("swift", &["apps/ios", "."]), runner("pytest", &["py"])];
    let zones = [ZoneConfig { name: "a".into(), paths: vec!["crates/a".into()] }];
    for (left_out, expected) in [
        (vec!["crates/b/Cargo.toml", "crates/b/src/lib.rs"], vec!["crates/b"]),
        (vec!["apps/ios/Package.swift"], vec!["apps/ios"]),
        (vec!["apps/ios/Cargo.toml", "apps/ios/Package.swift"], vec!["apps/ios"]),
        (vec!["Cargo.toml", "Package.swift"], vec![]),
        (vec!["apps/ios/sub/Package.swift", "tools/Package.swift"], vec![]),
        (vec!["py/setup/Package.swift"], vec![]),
        (vec!["crates/a/inner/Cargo.toml"], vec![]),
        (vec!["crates/b/Cargo.lock", "crates/b/README.md"], vec![]),
    ] {
        let left_out: BTreeSet<String> = left_out.into_iter().map(String::from).collect();
        let named: Vec<String> = undrafted_manifests(&left_out, &runners, &zones).into_iter().collect();
        assert_eq!(named, expected, "{left_out:?}");
    }
    let inside = [runner("cargo", &["crates/b/sub"])];
    let left_out = BTreeSet::from(["crates/b/Cargo.toml".to_string()]);
    assert!(undrafted_manifests(&left_out, &inside, &zones).is_empty());
}
