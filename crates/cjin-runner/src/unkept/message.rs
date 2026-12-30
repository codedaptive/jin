use super::Unkept;
use cjin_rows::Ran;

impl Unkept {
    pub fn message(&self, ran: Ran<'_>) -> String {
        match self {
            Self::Changed(file) => cjin_rows::changed_while(file, ran),
            Self::LateReports => cjin_rows::late_reports(ran),
            Self::Lost => {
                let (Ran::Test { tests_left, .. } | Ran::Listing { tests_left, .. }) = ran;
                format!("the system lost reports of changes during the run; {}.", cjin_rows::tests_left(tests_left))
            }
        }
    }
}

#[cfg(test)]
#[path = "message_tests.rs"]
mod tests;
