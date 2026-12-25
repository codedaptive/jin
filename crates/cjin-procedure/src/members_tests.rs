use super::members::members;
use crate::Runners;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use std::collections::BTreeMap;

struct StandInRunner {
    builds: BTreeMap<(String, String), Option<bool>>,
}

impl Runner for StandInRunner {
    fn tool_versions(&self, _: &RunnerConfig, _: &std::path::Path) -> Option<Vec<(String, String)>> {
        None
    }

    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        todo!()
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        todo!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        todo!()
    }

    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        self.builds.get(&(case.id.clone(), file.to_string())).copied().flatten()
    }

    fn chain(&self, _: &TestCase) -> Chain {
        Chain::NoChain
    }
}

struct StandInRunners {
    runner: StandInRunner,
}

impl Runners for StandInRunners {
    fn runner(&self, _: &str) -> &dyn Runner {
        &self.runner
    }
}

#[test]
fn members_keeps_cases_built_from_any_changed_file() {
    let config = RunnerConfig {
        name: "rs".into(),
        kind: "cargo".into(),
        roots: vec!["a".into()],
        program: None,
    };
    let false_file = "a/data/y.rs".to_string();
    let other_file = "a/data/z.rs".to_string();
    let mut regs = cjin_store::Registrations::default();
    let mut asked = BTreeMap::new();
    let swift = RunnerConfig { name: "sw".into(), kind: "swift".into(), ..config.clone() };
    let configs = [config, swift];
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
        let mut builds = BTreeMap::from([((id.into(), false_file.clone()), first)]);
        let mut files = vec![&false_file];
        if second.is_some() {
            builds.insert((id.into(), other_file.clone()), second);
            files.push(&other_file);
        }
        let runners = StandInRunners { runner: StandInRunner { builds } };
        let row = (id.to_string(), key.unwrap_or("key").to_string(), "changed".to_string());
        let picked = members(&configs, &runners, &regs, vec![row.clone()], &files, &mut asked);
        assert_eq!(picked, if keep { vec![row] } else { vec![] }, "{id}");
    }
}
