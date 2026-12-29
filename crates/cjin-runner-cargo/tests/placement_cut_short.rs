// codechi:test zit
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use cjin_ting::Declaration;
use std::fs;

#[test]
fn cut_short_placement_lists_the_test_at_its_target() {
    let dir = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(dir.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    fs::create_dir_all(top.join("pkg/src")).unwrap();
    for (file, text) in [
        ("pkg/Cargo.toml", "[package]\nname = 'pkg'\nversion = '0.1.0'\nedition = '2021'\n[workspace]\n"),
        ("pkg/src/lib.rs", "#[cfg(test)] mod cut;\n#[cfg(test)] mod control;\n"),
        ("pkg/src/cut.rs", "#[test] fn cut_test() {}\n"),
        ("pkg/src/control.rs", "#[test] fn control_test() {}\n"),
    ] {
        fs::write(top.join(file), text).unwrap();
    }
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["pkg".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let tracked: std::collections::BTreeSet<String> = ["pkg/Cargo.toml", "pkg/src/lib.rs", "pkg/src/cut.rs", "pkg/src/control.rs"].map(String::from).into();
    let state = top.join("state");
    let ctx = Execution {
        config: &config, evaluator: &evaluator, state: &state, tracer: &cjin_tracer_procio::Procio,
        tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let ting = ting_fake::Fake {
        declarations: [
            ("cut_test".into(), vec![Declaration { path: "pkg/src/cut.rs".into(), qualified: "cut::cut_test".into() }]),
            ("control_test".into(), vec![Declaration { path: "pkg/src/control.rs".into(), qualified: "control::control_test".into() }]),
        ].into(),
        cut_short: [("cut_test".into(), "answer cut short".into())].into(),
        ..Default::default()
    };
    let runner = Cargo::new(ctx).listing_only().with_ting(&ting);
    let config = &config.runners[0];
    tracer_fake::settle(&top, None);
    let mut listed = runner.list(config, "pkg").unwrap().tests;
    listed.sort();
    assert_eq!(listed, ["r:pkg/unit/pkg::control::control_test", "r:pkg/unit/pkg::cut::cut_test"]);
    for (id, expected) in [
        ("r:pkg/unit/pkg::cut::cut_test", "pkg/src/"),
        ("r:pkg/unit/pkg::control::control_test", "pkg/src/control.rs"),
    ] {
        let case = TestCase::parse(id, config).unwrap();
        assert_eq!(runner.file_of(&case).unwrap(), expected, "{id}");
    }
    assert!(runner.ting_not_ready().is_none());
}
