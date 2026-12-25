use crate::{LateFault, Report};

impl Report {
    pub fn add_late_fault(&mut self, late: LateFault) {
        let Some(prior) = self.faults.iter_mut().find(|prior| prior.reason == late.fault.reason) else {
            self.faults.push(late.fault.clone());
            self.late_faults.push(late);
            return;
        };
        if let Some(mark) = self.late_faults.iter_mut().find(|mark| mark.fault.reason == late.fault.reason) {
            mark.met = mark.met.min(late.met);
        }
        for path in late.fault.paths {
            if !prior.paths.contains(&path) {
                prior.paths.push(path);
            }
        }
    }
}
