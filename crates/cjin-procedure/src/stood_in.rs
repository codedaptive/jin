use crate::cases::id_path;
use crate::failed_root::failed_root;
use cjin_cases::{RunnerConfig, TestCase};
use std::collections::BTreeMap;

pub(crate) fn stood_in(runners: &[RunnerConfig], failed: &BTreeMap<String, String>, pick: &str) -> bool {
    let fails = |runner: &RunnerConfig, path: &str| {
        failed_root(runner, path).is_some_and(|root| failed.contains_key(&cjin_cases::source_key(&runner.name, &root.path)))
    };
    if let Some((runner, case)) = runners.iter().find_map(|runner| Some((runner, TestCase::parse(pick, runner)?))) {
        return fails(runner, &id_path(&case));
    }
    runners.iter().any(|runner| fails(runner, pick)) && !runners.iter().any(|runner| runner.lists(pick) && !fails(runner, pick))
}
