use crate::prove::Run;
use cjin_report::Report;
use std::collections::BTreeMap;

pub(crate) type Unlistable = BTreeMap<(String, String), (String, Vec<(String, String)>)>;

pub(crate) fn listed(roots: &[(String, String)], file: &str) -> bool {
    !roots.iter().any(|(_, root)| crate::scope::within(std::slice::from_ref(root), file))
}

impl Run<'_> {
    pub(crate) fn report_plan(&self, report: &mut Report) -> Result<(), String> {
        report.plan = true;
        let unlistable = self.unlistable()?;
        let known = self.known(&self.undeclared_planned(), self.ask.include_ignored)?;
        self.plan(report, &unlistable, &known)?;
        report.total_unknown |= !unlistable.is_empty();
        for ((id, level), (why, _)) in &unlistable {
            let line = format!("{id} {level}: {why}");
            if !report.findings.contains(&line) {
                report.findings.push(line);
            }
        }
        if !self.decided.is_empty() {
            report.size = Some(self.plan_size(&unlistable)?);
        }
        Ok(())
    }
}
