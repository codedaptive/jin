use crate::{reason_suffix, result_id, Answer};
use cjin_cases::TestCase;

impl Answer {
    pub(crate) fn line(&self, case: &TestCase) -> String {
        let suffix = result_id(&self.result_id).map_or_else(String::new, |id| format!(" (result {id})"));
        format!("answered {} {}{}{suffix}", self.outcome, case.id, reason_suffix(self.reason.as_ref()))
    }
}
