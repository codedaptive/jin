use crate::prove::Run;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn report_plan(&self, report: &mut Report) -> Result<(), String> {
        report.plan = true;
        let known = self.known(&self.undeclared_planned(), self.ask.include_ignored)?;
        self.plan(report, &known);
        if !self.decided.is_empty() {
            report.size = Some(self.plan_size()?);
        }
        Ok(())
    }
}
