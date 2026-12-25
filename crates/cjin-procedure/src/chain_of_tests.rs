use crate::chain_of::chain_of;
use crate::Runners;
use cjin_cases::{JinConfig, RunnerConfig, TestCase, TestKind};
use cjin_rows::{Row, WT};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};

struct StandInRunner(Chain);

impl Runner for StandInRunner {
    fn tool_versions(&self, _: &RunnerConfig, _: &std::path::Path) -> Option<Vec<(String, String)>> {
        unreachable!()
    }

    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        unreachable!()
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        unreachable!()
    }

    fn chain(&self, _: &TestCase) -> Chain {
        self.0.clone()
    }
}

struct StandInRunners {
    cargo: StandInRunner,
    other: StandInRunner,
}

impl Runners for StandInRunners {
    fn runner(&self, kind: &str) -> &dyn Runner {
        if kind == "cargo" { &self.cargo } else { &self.other }
    }
}

#[test]
fn chain_of_a_case() {
    let configured = |name: &str, kind: &str| RunnerConfig {
        name: name.into(), kind: kind.into(), roots: vec!["a".into()], program: None,
    };
    let config = JinConfig { runners: vec![configured("rs", "cargo"), configured("py", "pytest")], ..Default::default() };
    let manifest = || Chain::Rows(vec![Row::new(WT, "a/Cargo.toml", "1")]);
    let runners = StandInRunners { cargo: StandInRunner(manifest()), other: StandInRunner(Chain::CannotTell) };
    let mut failures = Vec::new();
    for (label, runner, expected) in [
        ("cargo runner", "rs", manifest()),
        ("pytest runner", "py", Chain::CannotTell),
        ("unknown runner", "zz", Chain::NoChain),
    ] {
        let case = TestCase { id: format!("{runner}:x"), runner: runner.into(), kind: TestKind::Pytest { node: "x".into() } };
        if chain_of(&config, &runners, &case) != expected {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
