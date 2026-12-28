use crate::chosen_tests_struct::ChosenTests;
use crate::judged::Judged;
use crate::prove::Run;
use crate::selection::Selection;
use crate::store_ready::store_ready;
use crate::stored::stored;
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn judge_chosen(
        &mut self, id: &str, level: &str, picked: &Selection, chosen: &mut ChosenTests, report: &mut Report,
    ) -> Result<Judged, RunFault> {
        let judged = self.judge_held(id, level, picked, chosen, report);
        if judged.as_ref().is_err_and(|error| {
            matches!(error, RunFault::Stopped(StopKind::Bound, _))
                || matches!(error, RunFault::Failed(text) if store_ready(self.missing).err().as_ref() == Some(text))
        }) {
            report.pending.extend(chosen.cases.drain(..).chain(chosen.doubtful.drain(..)));
        }
        judged
    }

    fn judge_held(
        &mut self, id: &str, level: &str, picked: &Selection, chosen: &mut ChosenTests, report: &mut Report,
    ) -> Result<Judged, RunFault> {
        let key = (id.to_string(), level.to_string());
        let changed = self.scope.changed.get(&key).cloned().unwrap_or_default();
        let mut dropped = self.dropped(id, level, picked, &changed, &chosen.listed)?;
        dropped.ids.extend(chosen.elsewhere.iter().cloned());
        report.findings.extend(dropped.lines);
        chosen.cases.extend(dropped.cases);
        let files: BTreeMap<String, String> = self.files_of().into_iter().map(|(t, f)| (t.to_string(), f.to_string())).collect();
        let undeclared = self.undeclared_cases();
        let (wide, local): (Vec<_>, Vec<_>) = chosen.cases.iter().chain(&chosen.doubtful).cloned().partition(|(case, _)| {
            id != ROOT && undeclared.contains_key(&case.id)
        });
        let mut judged = stored(self.world, &self.scope, id, level, &changed, local, &files)?;
        if !wide.is_empty() {
            let wide = stored(self.world, &self.scope, ROOT, level, &changed, wide, &files)?;
            judged.unread.extend(wide.unread);
            judged.answered.extend(wide.answered);
            judged.to_run.extend(wide.to_run);
            judged.estimates.extend(wide.estimates);
            judged.rows.extend(wide.rows);
            judged.candidates.extend(wide.candidates);
            judged.claims.extend(wide.claims);
            judged.left_out.extend(wide.left_out);
            judged.retired.extend(wide.retired);
        }
        judged.dropped = dropped.ids;
        let doubtful: BTreeSet<String> = chosen.doubtful.iter().map(|(case, _)| case.id.clone()).collect();
        crate::spare::spare(self.world, &mut judged, &doubtful, &changed.files)?;
        judged.spared.extend(self.spared.remove(&key).unwrap_or_default());
        if self.scope.no_ting {
            let first = self.changed_first_ids(&judged.to_run, &files, &changed.files);
            crate::changed_tests_first::changed_tests_first(&mut judged.to_run, &mut judged.estimates, &first);
        }
        let answering: Vec<String> = judged.answered.iter().chain(&judged.spared).map(|(_, answer)| answer.result_id.clone()).collect();
        if !answering.is_empty() {
            self.world.store.hold_answered(&answering, &[], &[]).map_err(|e| format!("4:{e}"))?;
            store_ready(self.missing)?;
        }
        Ok(judged)
    }
}
