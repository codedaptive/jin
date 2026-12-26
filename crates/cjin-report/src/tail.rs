use crate::Report;
use cjin_cases::ToolFault;

impl Report {
    pub(crate) fn tail(&self, summary: String) -> Vec<String> {
        let summary = std::iter::once(summary);
        let default_base = self.default_base.iter().cloned();
        let (ending, others) = self.ending_faults();
        let others = others.iter().map(ToolFault::line);
        if matches!(self.exit, 1 | 5) {
            return others.chain(summary).chain(default_base).chain(self.stop_line.iter().cloned()).collect();
        }
        let stop = self.stop_line.iter().filter(|_| self.exit == 4).cloned();
        summary
            .chain(stop)
            .chain(others)
            .chain(default_base)
            .chain(ending.map(ToolFault::line))
            .collect()
    }
}
