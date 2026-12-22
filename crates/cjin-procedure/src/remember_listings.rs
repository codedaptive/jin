use crate::prove::Run;
use cjin_cases::RunnerConfig;

impl Run<'_> {
    pub(crate) fn remember_listings(&self, configs: &[RunnerConfig], refused: &cjin_discovery::Refused) -> Result<(), String> {
        for runner in configs {
            for target in &runner.roots {
                let source = format!("{}:{}", runner.name, target.path);
                let failed = refused.failed.contains(&source);
                if !refused.visited.contains(&source) || refused.faulted.iter().any(|(root, _)| root == &source)
                    || refused.tracer_faulted.contains(&source) || failed && runner.kind == "swift" {
                    continue;
                }
                let why = failed.then(|| {
                    refused.messages.iter().find(|m| m.starts_with(&format!("{source}:"))).cloned().unwrap_or_else(|| format!("{source}: its listing failed"))
                });
                crate::listing::remember_listing(self.world.store, &self.scope.states, &source, why.as_deref())?;
            }
        }
        Ok(())
    }
}
