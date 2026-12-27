use crate::RunnerConfig;
use std::collections::BTreeMap;

pub fn runner_kinds(runners: &[RunnerConfig]) -> BTreeMap<String, String> {
    runners.iter().map(|runner| (runner.name.clone(), runner.kind.clone())).collect()
}
