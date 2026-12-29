use crate::prove::Run;
use cjin_cases::RunnerConfig;

impl Run<'_> {
    pub(crate) fn remember_listings(
        &mut self, configs: &[RunnerConfig], refused: &cjin_discovery::Refused, relisted: &[String],
    ) -> Result<(), String> {
        for runner in configs {
            for target in &runner.roots {
                let source = cjin_cases::source_key(&runner.name, &target.path);
                if !refused.visited.contains(&source) || refused.stopped.as_ref().is_some_and(|(root, _, _)| root == &source)
                    || refused.unkept_root(&source) {
                    continue;
                }
                let failed = refused.failed.contains(&source);
                let faulted = refused.faulted.iter().any(|(root, _)| root == &source);
                if refused.not_kept(&source, &runner.kind) {
                    if failed && !faulted {
                        self.unkept_listings.insert(source.clone(), refused.listing_why(&source));
                    }
                    self.skipped_listings.insert(source);
                    continue;
                }
                if refused.stopped.is_some() && !failed && !relisted.contains(&source) {
                    continue;
                }
                let why = failed.then(|| refused.listing_why(&source));
                crate::listing::remember_listing(self.world.store, &self.scope.states, &source, why.as_deref())?;
            }
        }
        Ok(())
    }
}
