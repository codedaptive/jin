use super::Report;
use cjin_cases::ToolFault;

impl Report {
    pub fn add_fault(&mut self, fault: ToolFault) {
        if !self.faults.contains(&fault) {
            self.faults.push(fault);
        }
    }
}
