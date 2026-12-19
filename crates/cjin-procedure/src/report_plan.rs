use crate::prove::{Decision, Run};
use crate::unknown_root::unknown_root;
use std::collections::BTreeSet;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn report_plan(&self, report: &mut Report) -> Result<(), String> {
        report.plan = true;
        let known = self.known(&self.undeclared_planned(), self.ask.include_ignored)?;
        let mut seen = BTreeSet::new();
        let mut failed = BTreeSet::new();
        let mut blocked = BTreeSet::new();
        for key @ (id, _) in &self.order {
            let Some(Decision::Picked(picked)) = self.decided.get(key) else { continue };
            for (runner, _, target) in self.needed(id, picked) {
                let source = format!("{runner}:{target}");
                if seen.insert((id, source.clone())) {
                    if let Some((line, kept_failure)) = unknown_root(self.world, id, &source)? {
                        report.findings.push(line);
                        if kept_failure {
                            failed.insert(source.clone());
                        }
                    }
                }
                if failed.contains(&source) {
                    blocked.insert(key.clone());
                }
            }
        }
        self.plan(report, &known, &blocked);
        if !self.decided.is_empty() {
            report.size = Some(self.plan_size()?);
        }
        Ok(())
    }
}
