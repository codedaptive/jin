use crate::failed_root_line::failed_root_line;
use crate::prove::{Decision, Run};
use std::collections::BTreeMap;

pub(crate) type FailedRoots = BTreeMap<(String, String), BTreeMap<String, String>>;

impl Run<'_> {
    pub(crate) fn failed_roots(&self) -> Result<FailedRoots, cjin_runner::RunFault> {
        let mut out = FailedRoots::new();
        let config = self.world.config;
        if config.runners.iter().flat_map(|runner| &runner.roots).all(|root| root.failed.is_none()) {
            return Ok(out);
        }
        for (id, level) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(&(id.clone(), level.clone())) else { continue };
            for (runner, path, _) in self.needed(id, picked)? {
                let root = config.runner(&runner).and_then(|runner| runner.roots.iter().find(|root| root.path == path));
                let Some(said) = root.and_then(|root| root.failed.as_deref()) else { continue };
                let source = cjin_cases::source_key(&runner, &path);
                let line = failed_root_line(id, level, &source, said);
                out.entry((id.clone(), level.clone())).or_default().insert(source, line);
            }
        }
        Ok(out)
    }
}
