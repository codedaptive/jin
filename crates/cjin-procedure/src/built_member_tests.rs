// codechi:test zut
use crate::{builds_from_once::BuildsFromOnce, builds_from_once_tests::StandIn, built_member::built_member};
use cjin_cases::{JinConfig, RunnerConfig};

#[test]
fn keeps_cases_built_from_any_changed_file() {
    let cargo = RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let swift = RunnerConfig { name: "sw".into(), kind: "swift".into(), ..cargo.clone() };
    let config = JinConfig { runners: vec![cargo, swift], ..Default::default() };
    let files = [&"a/data/y.rs".to_string(), &"a/data/z.rs".to_string()];
    let mut regs = cjin_store::Registrations::default();
    for (id, key, first, second, keep) in [
        ("rs:a/unit/a::one_tests::aa", Some("cargo-v3:aa"), Some(false), None, false),
        ("rs:a/unit/a::one_tests::zz", None, Some(true), None, true),
        ("rs:a/unit/a::one_tests::none", None, None, None, false),
        ("rs:a/unit/a::one_tests::old", Some("old-key"), None, None, false),
        ("rs:a/unit/a::one_tests::stored", Some("cargo-v3:key"), None, None, true),
        ("sw:a.swift::Suite/test", None, None, None, true),
        ("zz:whatever", None, None, None, true),
        ("rs:a/unit/a::one_tests::two", None, Some(false), Some(true), true),
    ] {
        if let Some(key) = key {
            regs.by_test.entry(id.into()).or_default().insert(key.into(), Default::default());
        }
        let runners = StandIn { first, second, ..Default::default() };
        let once = BuildsFromOnce::new(&config, &runners);
        let inputs = if second.is_some() { &files[..] } else { &files[..1] };
        assert_eq!(built_member(&once, &config.runners, &regs, id, inputs), keep, "{id}");
    }
}
