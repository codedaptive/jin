use crate::prove::Run;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use std::time::Instant;

impl Run<'_> {
    pub(crate) fn check_placement(&mut self, report: &mut Report) -> Result<Option<RunFault>, RunFault> {
        let mut cut = None;
        if self.scope.no_ting {
            return Ok(cut);
        }
        for runner in &self.world.config.runners {
            let Some(error) = self.world.runners.runner(&runner.kind).ting_not_ready() else { continue };
            let error = crate::ting_error::ting_error(error, self.world.top);
            match error {
                stop @ RunFault::Stopped(StopKind::Bound, _) => {
                    cut.get_or_insert(stop);
                }
                error if cut.is_some() => {
                    self.told = crate::later_placement_error::later_placement_error(&error, Instant::now(), report, &mut self.placement_causes);
                    if self.told.is_some() {
                        break;
                    }
                }
                RunFault::Stopped(StopKind::Ended, ref text) => {
                    self.told = Some((StopKind::Ended, text.clone()));
                    return Err(error);
                }
                error => return Err(error),
            }
        }
        Ok(cut)
    }
}
