use crate::prove::Run;
use crate::cases::listing_fault;
use crate::select::Selection;
use cjin_cases::{RunnerConfig, TestRoot};
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn listing_configs(&mut self, selections: &[(String, String, &Selection)], report: &mut Report) -> Result<Vec<RunnerConfig>, String> {
        let mut wanted: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut wants: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
        for (id, level, picked) in selections {
            let (roots, faulted) = self.needed(id, picked)?;
            for (source, message) in faulted {
                listing_fault(report, &source, &message);
                wants.entry((id.clone(), level.clone())).or_default().insert(source.clone());
                self.failed.insert(source);
            }
            for (runner, target) in roots {
                wants.entry((id.clone(), level.clone())).or_default().insert(format!("{runner}:{target}"));
                wanted.entry(runner).or_default().insert(target);
            }
        }
        for (key, sources) in wants {
            self.wants.entry(key).or_default().extend(sources);
        }
        Ok(self.world.config.runners.iter().filter_map(|runner| {
            let roots: Vec<TestRoot> = wanted.get(&runner.name).into_iter().flatten()
                .filter(|root| {
                    let source = format!("{}:{root}", runner.name);
                    !self.listed.contains_key(&source) && !self.failed.contains(&source)
                })
                .map(|root| TestRoot::from(root.as_str())).collect();
            (!roots.is_empty()).then(|| RunnerConfig { roots, ..runner.clone() })
        }).collect())
    }
}
