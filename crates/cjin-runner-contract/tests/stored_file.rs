// codechi:test rit
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use cjin_runner_pytest::Pytest;
use cjin_runner_swift::Swift;
use std::{fs, path::Path};

pub fn check(driver: &Path) {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    fs::create_dir_all(top.join("a/src")).unwrap();
    fs::write(top.join("a/Cargo.toml"), "[package]\nname='a'\nversion='0.1.0'\n").unwrap();
    fs::write(top.join("a/src/lib.rs"), "#[test] fn t() {}\n").unwrap();
    fs::write(top.join("Package.swift"), "// swift-tools-version: 5.9\n").unwrap();
    let mut config = JinConfig::default();
    for (name, kind, root) in [("r", "cargo", "a"), ("s", "swift", ""), ("py", "pytest", "tests")] {
        config.runners.push(RunnerConfig {
            name: name.into(), kind: kind.into(), roots: vec![root.into()],
            program: Some(driver.to_string_lossy().into_owned()),
        });
    }
    let tracked = ["a/Cargo.toml".into(), "a/src/lib.rs".into(), "Package.swift".into()].into();
    let tracer = tracer_fake::Fake::new([]);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution {
        config: &config, tracked: &tracked, evaluator: &evaluator, state: &state,
        tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let store = store_memory::Memory::default();
    let cargo = Cargo::new(ctx).with_build_reads(&store);
    let swift = Swift::new(ctx, None);
    let python = Pytest::new(ctx);
    let fake = runner_fake::Fake::default();
    let check = |runner: &dyn Runner, name, id, expected| {
        let case = TestCase::parse(id, config.runner(name).unwrap()).unwrap();
        assert_eq!(runner.stored_file_of(&case), Ok(expected), "{id}");
        assert!(!driver.with_extension("started").exists(), "{id}");
    };
    check(&cargo, "r", "r:a/unit/a::t", None);
    check(&swift, "s", "s:Tests/ATests/::ATests.T/test()", None);
    check(&python, "py", "py:tests/test_a.py::test_x", Some("tests/test_a.py".into()));
    check(&fake, "r", "r:a/unit/a::t", None);
}
