use crate::{package_root, shown, Swift};
use cjin_cases::RunnerConfig;

impl Swift<'_> {
    pub(crate) fn package_key(&self, runner: &RunnerConfig, path: &str) -> Result<String, String> {
        let declared = self.ctx.config.runner(&runner.name).unwrap_or(runner);
        let root = package_root(declared, path).ok_or_else(|| format!(
            "{path} lies in no root of runner {}, so Jin cannot tell which Swift package builds it.", runner.name
        ))?;
        if !self.ctx.evaluator.top().join(&root).join("Package.swift").is_file() {
            return Err(format!("{} is a root of runner {}, but holds no Package.swift.", shown(&root), runner.name));
        }
        Ok(root)
    }
}
