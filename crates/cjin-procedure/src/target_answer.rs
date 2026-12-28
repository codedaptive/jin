use crate::builds_from_once::BuildsFromOnce;
use crate::prove::Run;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn target_answer(&self, once: &BuildsFromOnce, case: &TestCase, file: &str) -> Option<bool> {
        once.ask(case, file)
    }
}
