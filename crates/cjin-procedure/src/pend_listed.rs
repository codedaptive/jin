use crate::prove::Run;
use crate::select::Selection;
use cjin_report::Report;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn pend_listed(&mut self, selections: &[(String, String, &Selection)], report: &mut Report) -> Result<(), String> {
        let mut pending: BTreeSet<String> = report.pending.iter().map(|(case, _)| case.id.clone()).collect();
        for (id, level, picked) in selections {
            let stored = self.prepare(id, level, picked, report)?;
            report.findings.extend(stored.foreign);
            report.left_out.extend(stored.left_out.into_iter().map(|(case, path)| (case.id, path)));
            let answered_before = report.answered.len();
            report.answered.extend(stored.answered.into_iter().chain(stored.spared));
            report.first_stop(answered_before, report.ran.len());
            report.pending.extend(stored.to_run.into_iter().filter(|(case, _)| pending.insert(case.id.clone())));
        }
        Ok(())
    }
}
