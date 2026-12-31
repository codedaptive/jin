use crate::feedback_targets::feedback_targets;
use crate::listing_holds::listing_holds;
use crate::prove::Run;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn reach_feedback(
        &self, wanted: &BTreeMap<String, BTreeSet<String>>, feedback: &mut BTreeMap<String, BTreeSet<String>>,
    ) -> Result<(), RunFault> {
        let mut candidates = BTreeSet::new();
        for file in self.deferred.keys() {
            candidates.extend(self.scope.reach_of(self.world, file)?.iter()
                .filter(|test| self.reach_listed(test).is_none()).cloned());
        }
        let none = BTreeSet::new();
        for runner in &self.world.config.runners {
            let wanted = wanted.get(&runner.name).unwrap_or(&none);
            let unlisted = candidates.iter()
                .filter(|test| !wanted.iter().any(|target| listing_holds(runner, target, test))).cloned().collect();
            for (name, targets) in feedback_targets(
                std::slice::from_ref(runner), &unlisted, &self.scope.left_out, &self.scope.left_out_folders,
            ) {
                feedback.entry(name).or_default().extend(targets.difference(wanted).cloned());
            }
        }
        Ok(())
    }
}
