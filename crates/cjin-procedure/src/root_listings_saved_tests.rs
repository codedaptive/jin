// codechi:test zut
use super::root_listings_saved::root_listings_saved;
use cjin_cases::{JinConfig, RunnerConfig, TestRoot};

#[test]
fn root_listings_saved_counts_listings_of_configured_roots() {
    let config = JinConfig {
        runners: vec![RunnerConfig {
            name: "py".into(), kind: "pytest".into(), roots: vec![TestRoot::from("a"), TestRoot::from("b")], program: None,
        }],
        ..JinConfig::default()
    };
    for (name, saved, expected) in [
        ("configured_root", &["py:a"][..], 1usize),
        ("per_file_target", &["py:a/src.py"][..], 0),
        ("other_runner_name", &["rs:a"][..], 0),
        ("two_listings_of_one_root", &["py:a", "py:a"][..], 2),
        ("root_beside_target", &["py:a", "py:a/src.py", "py:b/src.py"][..], 1),
    ] {
        let saved: Vec<String> = saved.iter().map(|source| source.to_string()).collect();
        assert_eq!(root_listings_saved(&config, &saved), expected, "{name}");
    }
}
