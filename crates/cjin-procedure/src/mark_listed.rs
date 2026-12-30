use crate::prove::Run;
use cjin_cases::RunnerConfig;
use cjin_discovery::Refused;

impl Run<'_> {
    pub(crate) fn mark_listed(&mut self, configs: &[RunnerConfig], refused: &Refused, cut: bool) {
        for runner in configs {
            for root in &runner.roots {
                let source = cjin_cases::source_key(&runner.name, &root.path);
                if !self.temp_sources.contains(&source) && !self.unkept_roots.contains(&source)
                    && (!cut || self.listing_cut.visited.contains(&source) && !refused.failed.contains(&source)) {
                    self.listed.entry(source).or_default();
                }
            }
        }
    }
}
