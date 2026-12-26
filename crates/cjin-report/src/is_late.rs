use crate::Report;

impl Report {
    pub fn is_late(&self, reason: &str) -> bool {
        self.late_faults.iter().any(|late| late.fault.reason == reason)
    }
}
