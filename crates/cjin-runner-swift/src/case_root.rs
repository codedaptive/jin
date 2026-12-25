use crate::{package_root, Swift};
use cjin_cases::{RunnerConfig, TestCase, TestKind};

impl Swift<'_> {
    pub(crate) fn case_root(&self, runner: &RunnerConfig, case: &TestCase) -> Option<String> {
        let TestKind::Swift { .. } = case.kind else { return None };
        package_root(self.ctx.config.runner(&runner.name).unwrap_or(runner), &case.file()).map(|root| cjin_runner::root_key(&root))
    }
}
