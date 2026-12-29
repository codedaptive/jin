use crate::failed_root::failed_root;
use crate::prove::Run;
use cjin_cases::{RunnerConfig, TestRoot};
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn unlisted_configs(&self, targets: &BTreeMap<String, BTreeSet<String>>) -> Vec<RunnerConfig> {
        self.world.config.runners.iter().filter_map(|runner| {
            let roots: Vec<TestRoot> = targets.get(&runner.name).into_iter().flatten()
                .filter(|root| !self.listed.contains_key(&cjin_cases::source_key(&runner.name, root)))
                .map(|root| TestRoot {
                    failed: failed_root(runner, root).filter(|holding| holding.path == *root).and_then(|holding| holding.failed.clone()),
                    ..TestRoot::from(root.as_str())
                }).collect();
            (!roots.is_empty()).then(|| RunnerConfig { roots, ..runner.clone() })
        }).collect()
    }
}
