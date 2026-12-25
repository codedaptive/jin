use crate::prove::Run;
use crate::scope::within;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn target_contains(&self, case: &TestCase, folder: &[String], file: &str) -> bool {
        self.target_answer(case, file).unwrap_or_else(|| within(folder, file))
    }
}
