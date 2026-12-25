use crate::Report;

impl Report {
    pub fn faults_outrank(&self) -> bool {
        self.faults.iter().any(|fault| !self.late_faults.iter().any(|late| late.fault.reason == fault.reason))
    }
}
