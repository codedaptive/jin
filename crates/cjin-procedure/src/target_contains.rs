use crate::prove::Run;
use crate::scope::within;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn target_contains(&self, case: &TestCase, folder: &[String], file: &str) -> bool {
        let kind = self.world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
        self.world.runners.runner(kind).builds_from(case, file).unwrap_or_else(|| within(folder, file))
    }
}
