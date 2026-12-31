use super::Report;
use cjin_cases::ToolFault;

impl Report {
    pub fn add_fault(&mut self, fault: ToolFault) {
        self.late_faults.retain(|late| late.fault.reason != fault.reason);
        if let Some(prior) = self.faults.iter_mut().find(|prior| prior.reason == fault.reason) {
            for path in fault.paths {
                if !prior.paths.contains(&path) {
                    prior.paths.push(path);
                }
            }
        } else {
            self.faults.push(fault);
        }
        let mut faults = std::mem::take(&mut self.faults);
        faults.sort_by_key(|fault| self.is_late(&fault.reason));
        self.faults = faults;
    }
}
