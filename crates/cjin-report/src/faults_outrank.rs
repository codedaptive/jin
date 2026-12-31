use crate::Report;

impl Report {
    pub fn faults_outrank(&self) -> bool {
        self.faults.iter().any(|fault| !self.is_late(&fault.reason))
    }
}
