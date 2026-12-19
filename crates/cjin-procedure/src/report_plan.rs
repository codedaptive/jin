use crate::prove::{Decision, Run};
use cjin_report::Report;
use std::collections::BTreeMap;

impl Run<'_> {
    pub(crate) fn report_plan(&self, report: &mut Report) -> Result<(), String> {
        report.plan = true;
        let unlistable = self.unlistable()?;
        let known = self.known(&self.undeclared_planned(), self.ask.include_ignored)?;
        let mut unanswered = BTreeMap::new();
        for key in &self.order {
            if unlistable.contains_key(key) {
                continue;
            }
            if let Some(Decision::Picked(picked)) = self.decided.get(key) {
                unanswered.insert(key.clone(), self.unanswered_roots(&key.0, picked)?);
            }
        }
        self.plan(report, &unlistable, &known, &unanswered);
        report.total_unknown |= !unlistable.is_empty();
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
