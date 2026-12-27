use crate::prove::Run;
use crate::selection::Selection;
use crate::store_leaves_ending::store_leaves_ending;
use crate::store_not_ready::store_not_ready;
use crate::store_ready::store_ready;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};

impl Run<'_> {
    pub(crate) fn placement_cut(&mut self, stop: RunFault, picks: &[(String, String, Selection)], report: &mut Report) -> Result<(), RunFault> {
        let cut = self.prepare_at_cut(stop, picks, report);
        if cut.is_ok() && self.told.is_none() {
            return cut;
        }
        self.report_prepared(report);
        report.exit = cjin_report::finish::exit_code(report);
        cut
    }

    fn prepare_at_cut(&mut self, stop: RunFault, picks: &[(String, String, Selection)], report: &mut Report) -> Result<(), RunFault> {
        let pending = report.pending.len();
        for (id, level, picked) in picks {
            if self.failed_for(id, level).is_some() && !self.unlistable_nodes.contains_key(id) {
                continue;
            }
            let mut chosen = self.chosen_tests(id, level, picked, report)?;
            match self.judge_chosen(id, level, picked, &mut chosen, report) {
                Ok(stored) => {
                    self.prepared.insert((id.clone(), level.clone()), stored);
                }
                Err(RunFault::Failed(error)) if store_ready(self.missing).err().as_ref() == Some(&error) => {
                    if !store_leaves_ending(self.missing, self.bound.now(), cjin_discovery::work_stopped_at(true), report) {
                        report.add_fault(store_not_ready());
                    }
                }
                Err(RunFault::Stopped(StopKind::Bound, _)) => {}
                Err(error) => return Err(error),
            }
        }
        if report.pending.len() == pending && self.prepared.values().all(|stored| stored.to_run.is_empty()) {
            if let Err(error) = store_ready(self.missing) {
                return Err(if store_leaves_ending(self.missing, self.bound.now(), cjin_discovery::work_stopped_at(true), report) {
                    stop
                } else {
                    RunFault::Failed(error)
                });
            }
            return self.prepared.values().try_for_each(|stored| stored.retire_pending(self.world)).map_err(RunFault::Failed);
        }
        Err(stop)
    }
}
