use crate::Report;
use cjin_cases::ToolFault;

impl Report {
    pub(crate) fn tail(&self, summary: String) -> Vec<String> {
        let ending = std::iter::once(summary).chain(self.stop_line.iter().cloned());
        if self.exit == 1 {
            return self.faults.iter().map(ToolFault::line).chain(ending).collect();
        }
        ending.chain(self.faults.iter().skip(1).chain(self.faults.first()).map(ToolFault::line)).collect()
    }
}
