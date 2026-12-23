use crate::prove::Run;
use cjin_cases::{RunnerConfig, TestRoot};
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn unlisted_configs(&self, targets: &BTreeMap<String, BTreeSet<String>>) -> Vec<RunnerConfig> {
        self.world.config.runners.iter().filter_map(|runner| {
            let roots: Vec<TestRoot> = targets.get(&runner.name).into_iter().flatten()
                .filter(|root| !self.listed.contains_key(&format!("{}:{root}", runner.name)))
                .map(|root| TestRoot::from(root.as_str())).collect();
            (!roots.is_empty()).then(|| RunnerConfig { roots, ..runner.clone() })
        }).collect()
    }
}
