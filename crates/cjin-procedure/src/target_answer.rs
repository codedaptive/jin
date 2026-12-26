use crate::prove::Run;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn target_answer(&self, case: &TestCase, file: &str) -> Option<bool> {
        let kind = self.world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
        self.world.runners.runner(kind).builds_from(case, file)
    }
}
