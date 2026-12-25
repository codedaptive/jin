use crate::prove::Run;
use cjin_cases::RunnerConfig;

impl Run<'_> {
    pub(crate) fn remember_listings(&mut self, configs: &[RunnerConfig], refused: &cjin_discovery::Refused) -> Result<(), String> {
        for runner in configs {
            for target in &runner.roots {
                let source = format!("{}:{}", runner.name, target.path);
                if !refused.visited.contains(&source) || refused.stopped.as_ref().is_some_and(|(root, _)| root == &source) {
                    continue;
                }
                let failed = refused.failed.contains(&source);
                let faulted = refused.faulted.iter().any(|(root, _)| root == &source);
                if faulted || refused.tracer_faulted.contains(&source) || failed && runner.kind == "swift" {
                    let why = refused.listing_why(&source);
                    let prefix = format!("{source}: ");
                    if failed && !faulted && !cjin_runner::at_bound(why.strip_prefix(&prefix).unwrap_or(&why)) {
                        self.unkept_listings.insert(source.clone(), why);
                    }
                    self.skipped_listings.insert(source);
                    continue;
                }
                if refused.stopped.is_some() {
                    continue;
                }
                let why = failed.then(|| refused.listing_why(&source));
                crate::listing::remember_listing(self.world.store, &self.scope.states, &source, why.as_deref())?;
            }
        }
        Ok(())
    }
}
