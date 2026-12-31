use crate::prove::Run;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn report_plan(&self, report: &mut Report) -> Result<(), cjin_runner::RunFault> {
        report.plan = true;
        let unlistable = self.unlistable()?;
        let known = self.known(&self.undeclared_planned(), self.ask.include_ignored)?;
        let failed = self.failed_roots()?;
        self.plan(report, &unlistable, &failed, &known)?;
        for ((id, level), why) in unlistable {
            let line = format!("{id} {level}: {why}");
            if !report.findings.contains(&line) {
                report.findings.push(line);
            }
        }
        if !self.decided.is_empty() {
            report.size = Some(self.plan_size(report, &failed)?);
        }
        Ok(())
    }
}
