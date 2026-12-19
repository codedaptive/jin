use crate::prove::Run;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn report_plan(&self, report: &mut Report) -> Result<(), String> {
        report.plan = true;
        let (unlistable, available) = self.unlistable(report)?;
        let known = self.known(&self.undeclared_planned(), self.ask.include_ignored)?;
        self.plan(report, &unlistable, &known);
        report.planned.extend(self.unkept(available)?);
        for ((id, level), why) in unlistable {
            let line = format!("{id} {level}: {why}");
            if !report.findings.contains(&line) {
                report.findings.push(line);
            }
        }
        if !self.decided.is_empty() {
            report.size = Some(self.plan_size()?);
        }
        Ok(())
    }
}
