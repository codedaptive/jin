use super::bound_message;
use cjin_cases::TestCase;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub outcome: String,
    pub result_id: String,
    pub message: String,
    pub reason: Option<cjin_rows::Reason>,
}

impl Answer {
    pub(super) fn append_text(&self, case: &TestCase, lines: &mut Vec<String>) {
        lines.push(self.line(case));
        if self.outcome != "pass" {
            lines.extend(bound_message(self.message.trim()).lines().map(|l| format!("    {l}")));
        }
    }
}
