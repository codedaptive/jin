use crate::Refused;
use cjin_runner::MetFault;

impl Refused {
    pub(crate) fn add_fault(&mut self, faults: impl IntoIterator<Item = MetFault>, tracer_reason: Option<&str>) {
        let faults: Vec<_> = faults.into_iter().collect();
        let mut seen = std::collections::HashSet::new();
        for met in cjin_runner::met_in_order(&faults) {
            let reason = met.fault.reason.as_str();
            if tracer_reason == Some(met.cause.as_str()) && reason != cjin_cases::NO_TEMP_FOLDER {
                if !self.findings.contains(&met.cause) {
                    self.findings.push(met.cause.clone());
                }
                continue;
            }
            let tool = match reason {
                cjin_cases::NO_TEMP_FOLDER => "ccjin",
                _ => met.cause.split_once(": ").map_or("ccjin", |(tool, _)| tool),
            };
            if seen.insert((tool, reason)) {
                self.met_faults.push(met.clone());
            }
        }
    }
}
