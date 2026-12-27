use crate::level::Step;
use crate::prove::Run;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn unreadable_hold(&mut self, id: &str, level: &str, report: &mut Report) -> Option<Step> {
        if !cjin_rows::never_equal(&self.scope.code(id).0) {
            return None;
        }
        let why = format!("{level} has no receipt in {id}: a file it holds is unreadable");
        let finding = format!("{why}.");
        report.findings.push(finding.clone());
        self.unreadable_holders.push((id.to_string(), finding));
        Some(Step::Blocked(why))
    }
}
