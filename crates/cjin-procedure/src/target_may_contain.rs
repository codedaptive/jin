use crate::builds_from_once::BuildsFromOnce;
use crate::call_stopped::call_stopped;
use crate::prove::Run;
use crate::scope::within;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn target_may_contain(&self, once: &BuildsFromOnce, case: &TestCase, folder: &[String], file: &str) -> bool {
        let answer = self.target_answer(once, case, file);
        may_contain(answer, call_stopped(), within(folder, file))
    }
}

fn may_contain(answer: Option<bool>, stopped: bool, inside: bool) -> bool {
    answer.unwrap_or(stopped || inside)
}

#[cfg(test)]
#[path = "target_may_contain_tests.rs"]
mod tests;
