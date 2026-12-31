// codechi:test zut
use crate::unbuilt_roots::unbuilt_roots;
use cjin_cases::{JinConfig, RunnerConfig, TestRoot};

type Pairs = &'static [(&'static str, &'static str)];

#[test]
fn unbuilt_roots_needs_every_cargo_runner_of_the_root_recorded() {
    let rows: [(&str, Pairs, Pairs, &[&str]); 5] = [
        ("one runner, recorded", &[("rust", "cargo")], &[("rust", "bad")], &["bad"]),
        ("two runners, one recorded", &[("rust", "cargo"), ("other", "cargo")], &[("rust", "bad")], &[]),
        ("two runners, both recorded", &[("rust", "cargo"), ("other", "cargo")], &[("rust", "bad"), ("other", "bad")], &["bad"]),
        ("recorded under a runner that is not cargo", &[("rust", "pytest")], &[("rust", "bad")], &[]),
        ("none recorded", &[("rust", "cargo")], &[], &[]),
    ];
    for (row, runners, failed, expected) in rows {
        let config = JinConfig {
            runners: runners.iter().map(|(name, kind)| RunnerConfig {
                name: name.to_string(), kind: kind.to_string(), roots: vec![TestRoot::from("bad")], program: None,
            }).collect(),
            ..JinConfig::default()
        };
        let failed = failed.iter()
            .map(|(name, root)| ((name.to_string(), root.to_string()), "1:cargo metadata failed".to_string()))
            .collect();
        assert_eq!(unbuilt_roots(&config, &failed).iter().collect::<Vec<_>>(), expected, "{row}");
    }
}
