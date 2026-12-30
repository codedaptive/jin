use super::Unkept;
use cjin_rows::Ran;

impl Unkept {
    pub fn message(&self, ran: Ran<'_>) -> String {
        match self {
            Self::Changed(file) => cjin_rows::changed_while(file, ran),
            Self::LateReports => cjin_rows::late_reports(ran),
        }
    }
}

#[cfg(test)]
#[path = "message_tests.rs"]
mod tests;
