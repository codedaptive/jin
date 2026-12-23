use crate::Report;
use cjin_cases::ToolFault;

impl Report {
    pub(crate) fn tail(&self, summary: String) -> Vec<String> {
        let summary = std::iter::once(summary);
        if matches!(self.exit, 1 | 5) {
            return self.faults.iter().map(ToolFault::line).chain(summary).chain(self.stop_line.iter().cloned()).collect();
        }
        summary.chain(self.faults.iter().skip(1).chain(self.faults.first()).map(ToolFault::line)).collect()
    }
}
