use crate::builds_from_once::BuildsFromOnce;
use crate::prove::Run;
use crate::scope::within;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn target_contains(&self, once: &BuildsFromOnce, case: &TestCase, folder: &[String], file: &str) -> bool {
        once.ask(case, file).unwrap_or_else(|| within(folder, file))
    }
}
