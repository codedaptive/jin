// codechi:test zit
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use cjin_runner_pytest::Pytest;
use cjin_runner_swift::Swift;
use cjin_ting::{Declaration, NotReady, Passage, Reach, TestFile, Ting, TingError};
use std::{collections::BTreeMap, fs, path::Path};

#[allow(dead_code)]
pub(crate) struct Answer(pub Option<TingError>);

impl Ting for Answer {
    fn ready(&self) -> Result<(), NotReady> { panic!("ready must not be asked") }
    fn check_fresh(&self) -> Result<(), TingError> { panic!("freshness must not be asked") }
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { panic!("unexpected question") }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { panic!("unexpected question") }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { panic!("unexpected question") }
    fn dependents(&self, _: &[String], _: &[String]) -> Result<Reach, TingError> { panic!("unexpected question") }
    fn declared(&self, _: &str) -> Result<Vec<Declaration>, TingError> { panic!("unexpected question") }
    fn declared_all(&self, _: &[String], _: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        match &self.0 { Some(error) => Err(error.clone()), None => Ok(BTreeMap::new()) }
    }
    fn mentioned_all(&self, _: &[String], _: &str) -> Result<BTreeMap<String, Vec<String>>, TingError> {
        match &self.0 { Some(error) => Err(error.clone()), None => Ok(BTreeMap::new()) }
    }
}

struct NoTing;
impl Ting for NoTing {
    fn ready(&self) -> Result<(), NotReady> { panic!("unexpected question") }
    fn check_fresh(&self) -> Result<(), TingError> { panic!("unexpected question") }
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { panic!("unexpected question") }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { panic!("unexpected question") }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { panic!("unexpected question") }
    fn dependents(&self, _: &[String], _: &[String]) -> Result<Reach, TingError> { panic!("unexpected question") }
    fn declared(&self, _: &str) -> Result<Vec<Declaration>, TingError> { panic!("unexpected question") }
    fn declared_all(&self, _: &[String], _: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> { panic!("unexpected question") }
    fn mentioned_all(&self, _: &[String], _: &str) -> Result<BTreeMap<String, Vec<String>>, TingError> { panic!("unexpected question") }
}

pub fn check(driver: &Path) {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    fs::create_dir_all(top.join("a/src")).unwrap();
    fs::write(top.join("a/Cargo.toml"), "[package]\nname='a'\nversion='0.1.0'\n").unwrap();
    fs::write(top.join("a/src/lib.rs"), "#[test] fn t() {}\n").unwrap();
    fs::write(top.join("Package.swift"), "// swift-tools-version: 5.9\n").unwrap();
    let mut config = JinConfig::default();
    for (name, kind, root) in [("r", "cargo", "a"), ("s", "swift", ""), ("py", "pytest", "tests")] {
        config.runners.push(RunnerConfig { name: name.into(), kind: kind.into(), roots: vec![root.into()], program: Some(driver.to_string_lossy().into_owned()) });
    }
    let tracked = ["a/Cargo.toml".into(), "a/src/lib.rs".into(), "Package.swift".into()].into();
    let tracer = tracer_fake::Fake::new([]);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &tracer, tools: None, events: None };
    let store = store_memory::Memory::default();
    let cargo = Cargo::new(ctx, &tracked).with_build_reads(&store).with_ting(&NoTing);
    let swift = Swift::new(ctx, &tracked, Some(&NoTing), 1).planning();
    let python = Pytest::new(ctx);
    let fake = runner_fake::Fake::default();
    for (runner, name, root, id, unknown) in [
        (&cargo as &dyn Runner, "r", "a", "r:a/unit/a::t", true),
        (&swift, "s", "", "s:Tests/ATests/::ATests.T/test()", true),
        (&python, "py", "tests", "py:tests/test_a.py::test_x", false),
        (&fake, "r", "a", "r:a/unit/a::t", false),
    ] {
        let ids = vec![id.to_owned()];
        let expected = if unknown { ids.clone() } else { vec![] };
        assert_eq!(runner.plan_places(config.runner(name).unwrap(), root, &ids), expected, "{id}");
        assert_eq!(runner.ting_not_ready(), None, "{id}");
        assert!(!driver.with_extension("started").exists(), "{id}");
    }
}
