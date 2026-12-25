use crate::prove::Run;
use crate::select::Selection;
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn pend_listed(&mut self, selections: &[(String, String, &Selection)], report: &mut Report) -> Result<(), String> {
        let files: BTreeMap<String, String> = self.files_of().into_iter().map(|(t, f)| (t.to_string(), f.to_string())).collect();
        let mut pending: BTreeSet<String> = report.pending.iter().map(|(case, _)| case.id.clone()).collect();
        for (id, level, picked) in selections {
            let (mut cases, doubtful) = self.cases(id, level, picked, report)?;
            cases.extend(doubtful);
            let changed = self.scope.changed.get(&(id.clone(), level.clone())).cloned().unwrap_or_default();
            let stored = crate::stored::stored(self.world, &self.scope, id, level, &changed, cases, &files, false)?;
            report.pending.extend(stored.to_run.into_iter().filter(|(case, _)| pending.insert(case.id.clone())));
        }
        Ok(())
    }
}
