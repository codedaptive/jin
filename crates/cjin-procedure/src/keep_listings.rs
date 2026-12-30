use crate::prove::Run;
use cjin_cases::RunnerConfig;
use cjin_discovery::Refused;
use cjin_runner::{RunFault, StopKind};

impl Run<'_> {
    pub(crate) fn keep_listings(
        &mut self, configs: &[RunnerConfig], refused: &mut Refused, relisted: &[String],
    ) -> Result<Option<(String, String, StopKind)>, RunFault> {
        let stopped = refused.stopped.clone();
        if stopped.is_some() {
            self.listing_cut.visited = refused.visited.clone();
        }
        self.remember_listings(configs, refused, relisted)?;
        crate::record_whole_listings::record_whole_listings(&mut self.listed, refused);
        refused.failed.retain(|source| !self.temp_sources.contains(source));
        self.refused_roots.extend(crate::refused_roots::refused_roots(refused));
        self.failed.extend(refused.failed.iter().filter(|source| stopped.as_ref().is_none_or(|(root, _, _)| root != *source)).cloned());
        Ok(stopped)
    }
}
