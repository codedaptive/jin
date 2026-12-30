use crate::prove::Run;
use crate::report_ignored::report_ignored;
use crate::selection::Selection;
use cjin_report::Report;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn run_listed(
        &mut self, nodes: &[(String, Vec<String>)], picks: &[(String, String, Selection)],
        reaches: &BTreeMap<(String, String), BTreeSet<String>>, gone: &mut Option<String>, report: &mut Report,
    ) -> Result<(), RunFault> {
        self.settle_uncovered(report)?;
        self.report_unlistable(nodes, report)?;
        report_ignored(self, report)?;
        if self.place_after_listing(gone, picks, report)? {
            return Ok(());
        }
        if !self.ask.include_ignored {
            for (id, level, picked) in picks {
                let key = (id.clone(), level.clone());
                let changed = self.scope.changed.get(&key).map(|c| c.files.as_slice()).unwrap_or_default();
                self.forget_reached(picked, &reaches[&key], changed, id, level)?;
            }
        }
        crate::store_ready::store_ready(self.missing)?;
        self.run_nodes(nodes, report)?;
        self.temp_fault.as_ref().map_or(Ok(()), |(text, _)| Err(RunFault::Failed(text.clone())))
    }
}
