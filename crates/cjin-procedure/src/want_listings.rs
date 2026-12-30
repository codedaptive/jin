use crate::declared::Declared;
use crate::prove::Run;
use crate::selection::Selection;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

type Targets = BTreeMap<String, BTreeSet<String>>;

impl Run<'_> {
    pub(crate) fn want_listings(
        &mut self, selections: &[(String, String, &Selection)],
    ) -> Result<(BTreeMap<String, Declared>, Targets, Targets), RunFault> {
        let (without_level, mut feedback) = self.feedback_wanted()?;
        let mut wanted = Targets::new();
        let mut wants: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
        for (id, level, picked) in selections {
            for (runner, _, target) in self.needed(id, picked)? {
                wants.entry((id.clone(), level.clone())).or_default().insert(cjin_cases::source_key(&runner, &target));
                if let Some(roots) = feedback.get_mut(&runner) {
                    roots.remove(&target);
                }
                wanted.entry(runner).or_default().insert(target);
            }
        }
        for (key, sources) in wants {
            self.wants.entry(key).or_default().extend(sources);
        }
        self.reach_feedback(&wanted, &mut feedback)?;
        Ok((without_level, wanted, feedback))
    }
}
