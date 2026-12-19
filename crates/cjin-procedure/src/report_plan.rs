use crate::prove::Run;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn report_plan(&self, report: &mut Report) -> Result<(), String> {
        report.plan = true;
        let unlistable = self.unlistable()?;
        let known = self.known(&self.undeclared_planned(), self.ask.include_ignored)?;
        self.plan(report, &unlistable, &known);
        if !unlistable.is_empty() {
            let lines = unlistable.iter().map(|((id, level), why)| format!("{id} {level}: {why}"));
            report.refusal = Some(report.refusal.take().into_iter().chain(lines).collect::<Vec<_>>().join("\n"));
        }
        if !self.decided.is_empty() {
            report.size = Some(self.plan_size()?);
        }
        Ok(())
    }
}
