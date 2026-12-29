use crate::judged::Judged;
use crate::prove::Run;
use crate::selection::Selection;
use cjin_report::Report;
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn prepare(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report) -> Result<Judged, RunFault> {
        let mut chosen = self.chosen_tests(id, level, picked, report)?;
        let stored = self.judge_chosen(id, level, picked, &mut chosen, report)?;
        stored.retire_pending(self.world)?;
        Ok(stored)
    }
}
