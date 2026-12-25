use crate::Report;
use cjin_cases::ToolFault;

impl Report {
    pub(crate) fn ending_faults(&self) -> (Option<&ToolFault>, &[ToolFault]) {
        match self.faults.split_first() {
            Some((ending, others)) if !matches!(self.exit, 1 | 5) => (Some(ending), others),
            _ => (None, &self.faults),
        }
    }
}
