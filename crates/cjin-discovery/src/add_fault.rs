use crate::Refused;
use cjin_runner::MetFault;

impl Refused {
    pub(crate) fn add_fault(&mut self, fault: Option<MetFault>, tracer_fault: bool) {
        match fault {
            Some(met) if tracer_fault => {
                if !self.findings.contains(&met.cause) {
                    self.findings.push(met.cause);
                }
            }
            fault => self.met_faults.extend(fault),
        }
    }
}
