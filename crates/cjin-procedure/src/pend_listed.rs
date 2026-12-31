use crate::builds_from_once::BuildsFromOnce;
use crate::is_ting_wait_line::is_ting_wait_line;
use crate::pend_picks::pend_picks;
use crate::prove::Run;
use crate::selection::Selection;
use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use std::collections::BTreeSet;
use std::time::Instant;

impl Run<'_> {
    pub(crate) fn pend_listed(
        &mut self, selections: &[(String, String, &Selection)], report: &mut Report,
    ) -> Result<(), (Instant, RunFault)> {
        let (mut ended, mut first) = (false, None);
        for (id, level, picked) in selections {
            if !ended {
                match self.prepare(id, level, picked, report) {
                    Ok(stored) => {
                        let mut pending: BTreeSet<String> = report.pending.iter().map(|(case, _)| case.id.clone()).collect();
                        report.findings.extend(stored.foreign);
                        report.left_out.extend(stored.left_out.into_iter().map(|(case, path)| (case.id, path)));
                        let answered_before = report.answered.len();
                        report.answered.extend(stored.answered.into_iter().chain(stored.spared));
                        report.first_stop(answered_before, report.ran.len());
                        report.pending.extend(stored.to_run.into_iter().filter(|(case, _)| pending.insert(case.id.clone())));
                    }
                    Err(RunFault::Stopped(StopKind::Bound, error)) if is_ting_wait_line(&error) => (ended, self.wait_cut) = (true, Some(error)),
                    Err(error) => (ended, first) = (true, Some((Instant::now(), error))),
                }
            }
            pend_picks(self.listed_picks(id, level, picked), report);
        }
        first.map_or(Ok(()), Err)
    }

    fn listed_picks(&self, id: &str, level: &str, picked: &Selection) -> Vec<(TestCase, Vec<String>)> {
        let once = BuildsFromOnce::new(self.world.config, self.world.runners);
        self.listed.values().flatten().filter(|listed| listed.belongs_to(&self.scope, id, level))
            .map(|listed| (listed.case.clone(), self.why_left(&once, id, level, listed, picked)))
            .filter(|(_, why)| !why.is_empty()).collect()
    }
}
