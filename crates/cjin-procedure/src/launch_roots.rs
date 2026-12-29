use crate::listed_in::listed_in;
use cjin_cases::{JinConfig, TestCase};
use std::collections::BTreeMap;

pub(crate) fn launch_roots(config: &JinConfig, to_run: &[(TestCase, Vec<String>)]) -> BTreeMap<String, String> {
    to_run.iter().filter_map(|(case, _)| {
        let runner = config.runner(&case.runner)?;
        let root = listed_in(case, runner.roots.iter().map(|root| root.path.as_str()))?;
        Some((case.id.clone(), cjin_cases::source_key(&case.runner, root)))
    }).collect()
}

#[cfg(test)]
#[path = "launch_roots_tests.rs"]
mod tests;
