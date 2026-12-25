use crate::Report;
use cjin_cases::ToolFault;

impl Report {
    pub(crate) fn tail(&self, summary: String) -> Vec<String> {
        let summary = std::iter::once(summary);
        let default_base = self.default_base.iter().cloned();
        if matches!(self.exit, 1 | 5) {
            return self
                .faults
                .iter()
                .map(ToolFault::line)
                .chain(summary)
                .chain(default_base)
                .chain(self.stop_line.iter().cloned())
                .collect();
        }
        let stop = self.stop_line.iter().filter(|_| self.exit == 4).cloned();
        summary
            .chain(stop)
            .chain(self.faults.iter().skip(1).map(ToolFault::line))
            .chain(default_base)
            .chain(self.faults.first().map(ToolFault::line))
            .collect()
    }
}
