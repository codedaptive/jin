use super::Report;
use cjin_cases::ToolFault;

impl Report {
    pub fn add_fault(&mut self, fault: ToolFault) {
        let Some(prior) = self.faults.iter_mut().find(|prior| prior.reason == fault.reason) else {
            self.faults.push(fault);
            return;
        };
        for path in fault.paths {
            if !prior.paths.contains(&path) {
                prior.paths.push(path);
            }
        }
    }
}
