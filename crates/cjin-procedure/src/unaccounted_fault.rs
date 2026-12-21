use crate::prove::Run;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn unaccounted_fault(&self, report: &mut Report) {
        if report.stopped {
            return;
        }
        let present = |file: &str| match crate::file_present::file_present(&self.scope.states, self.world.rows, file) {
            Some(present) => present,
            None => self.scope.states.file(file) != cjin_rows::ABSENT,
        };
        let ids = crate::unaccounted::unaccounted(&self.owed, report, &self.gone, &present);
        if !ids.is_empty() {
            report.findings.push(format!(
                "{} picked tests ended neither run nor answered: {}; that is never a pass.",
                ids.len(), ids.join(", "),
            ));
            report.add_fault(cjin_cases::ToolFault::internal());
        }
    }
}
