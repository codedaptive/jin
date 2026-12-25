use crate::{holding_root, Pytest, RunnerConfig};

impl Pytest<'_> {
    pub(crate) fn runner_root(&self, runner: &RunnerConfig, target: &str) -> String {
        let roots = self.ctx.config.runner(&runner.name).map_or(&[][..], |r| r.roots.as_slice());
        holding_root(roots, target)
    }
}
